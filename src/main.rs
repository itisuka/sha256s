//! sha256s: stream files or stdin through SHA-256 in fixed-size chunks.

mod chunk;
mod sha256;

use std::env;
use std::fs::File;
use std::io::{self, BufReader};
use std::process::ExitCode;

use chunk::{hash_reader, parse_chunk, DEFAULT_CHUNK};

const USAGE: &str = "usage: sha256s [options] <file>...\n\n  -c, --chunk <bytes>   bytes per read (default 65536, max 8388608)\n  -q, --quiet           print the digest without the file name\n  -h, --help            print this text\n\nPass - as the file name to hash standard input.";

struct Options {
    chunk: usize,
    quiet: bool,
    files: Vec<String>,
}

fn parse_args(argv: Vec<String>) -> Result<Options, String> {
    let mut opts = Options {
        chunk: DEFAULT_CHUNK,
        quiet: false,
        files: Vec::new(),
    };
    let mut rest = argv.into_iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "-h" | "--help" => return Err(String::new()),
            "-q" | "--quiet" => opts.quiet = true,
            "-c" | "--chunk" => {
                let raw = rest
                    .next()
                    .ok_or_else(|| "missing value for --chunk".to_string())?;
                opts.chunk = parse_chunk(&raw)?;
            }
            other if other.starts_with("--chunk=") => {
                opts.chunk = parse_chunk(&other["--chunk=".len()..])?;
            }
            other if other.starts_with('-') && other != "-" => {
                return Err(format!("unknown option: {other}"));
            }
            other => opts.files.push(other.to_string()),
        }
    }
    if opts.files.is_empty() {
        return Err("no input files".to_string());
    }
    Ok(opts)
}

fn digest_of(name: &str, chunk: usize) -> io::Result<String> {
    if name == "-" {
        let stdin = io::stdin();
        let lock = stdin.lock();
        hash_reader(lock, chunk)
    } else {
        let file = File::open(name)?;
        hash_reader(BufReader::new(file), chunk)
    }
}

fn main() -> ExitCode {
    let argv: Vec<String> = env::args().skip(1).collect();
    match parse_args(argv) {
        Ok(opts) => {
            let mut failed = false;
            for name in &opts.files {
                match digest_of(name, opts.chunk) {
                    Ok(digest) => {
                        if opts.quiet {
                            println!("{digest}");
                        } else {
                            println!("{digest}  {name}");
                        }
                    }
                    Err(err) => {
                        eprintln!("sha256s: {name}: {err}");
                        failed = true;
                    }
                }
            }
            if failed {
                ExitCode::from(1)
            } else {
                ExitCode::SUCCESS
            }
        }
        Err(message) => {
            if !message.is_empty() {
                eprintln!("sha256s: {message}");
            }
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn defaults_apply() {
        let opts = parse_args(args(&["a.bin"])).unwrap();
        assert_eq!(opts.chunk, DEFAULT_CHUNK);
        assert!(!opts.quiet);
        assert_eq!(opts.files, vec!["a.bin".to_string()]);
    }

    #[test]
    fn chunk_flag_accepts_two_forms() {
        let spaced = parse_args(args(&["--chunk", "4096", "a.bin"])).unwrap();
        let joined = parse_args(args(&["--chunk=4096", "a.bin"])).unwrap();
        assert_eq!(spaced.chunk, 4096);
        assert_eq!(joined.chunk, 4096);
    }

    #[test]
    fn quiet_flag_sets_field() {
        let opts = parse_args(args(&["-q", "a.bin"])).unwrap();
        assert!(opts.quiet);
    }

    #[test]
    fn missing_file_is_rejected() {
        assert!(parse_args(args(&["--quiet"])).is_err());
    }

    #[test]
    fn unknown_flag_is_rejected() {
        assert!(parse_args(args(&["--nope", "a.bin"])).is_err());
    }

    #[test]
    fn dash_is_kept_as_file() {
        let opts = parse_args(args(&["-"])).unwrap();
        assert_eq!(opts.files, vec!["-".to_string()]);
    }
}
