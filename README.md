# sha256s

Streaming SHA-256 for files and standard input. Chunk size is a flag; memory stays flat no matter how large the file is.

## Quick start

```
cargo build --release
./target/release/sha256s exports/orders-2024.csv --chunk 65536
```

Sample run:

```
$ ./target/release/sha256s exports/orders-2024.csv
3f786850e387550fdab836ed7e6dc881de23001b2d2b0ba1a9b4b0e4a1e1d0a5  exports/orders-2024.csv
```

Reading from a pipe works the same way; `-` is the stdin file name:

```
cat exports/orders-2024.csv | ./target/release/sha256s - --quiet
```

## Flags

| Flag | Value | Default | Notes |
| --- | --- | --- | --- |
| `-c`, `--chunk` | bytes | `65536` | one read per chunk, clamped to 1..8388608 |
| `-q`, `--quiet` | none | off | digest only, no file name column |
| `-h`, `--help` | none | | usage text, exits 2 |
| `--chunk=N` | bytes | | same as `--chunk N` |

Flags may appear before or after file names. `-` is treated as a file, not a flag.

## Output

Each digest line is `<hex>  <name>` with two spaces, matching the `sha256sum` layout. `--quiet` drops the name and prints the hex alone.

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | every input hashed |
| `1` | at least one input could not be read |
| `2` | bad flags or no input files |

## How it works

`src/sha256.rs` holds the compression function and the padding rule; `src/chunk.rs` validates the chunk size and feeds blocks to the hasher; `src/main.rs` parses argv and prints one line per file. Nothing is buffered beyond one chunk plus a 64-byte block.

## Tests

```
cargo test
```

Vectors for the empty string, `abc` and the two-block sample message are pinned in `src/sha256.rs`, next to a test that 37-byte updates match a single update.

## Limits

- Chunk sizes above 8388608 bytes are rejected; raise `MAX_CHUNK` if you need bigger reads.
- Directories are not walked; pass files explicitly or use a shell glob.
- Symlinks are followed, not reported.
