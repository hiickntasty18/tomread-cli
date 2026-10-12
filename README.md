# tomread-cli

`tomread` prints the value and the type of one or more dotted keys from a
TOML file. It is meant for shell scripts that keep archive manifests in TOML
and only need a couple of fields from them.

## Quick start

```
cargo build --release
./target/release/tomread-cli archives/2024-06.toml archive.name archive.parts
```

Input, `archives/2024-06.toml`:

```toml
[archive]
name = "2024-06"
parts = ["part-00.tar", "part-01.tar"]
compressed = true
bytes = 48213

[archive.owner]
team = "storage"
```

Output:

```
archive.name = "2024-06" (string)
archive.parts = ["part-00.tar", "part-01.tar"] (array)
```

## Options and exit codes

The command takes a file path followed by one or more dotted keys. There are
no flags yet; unknown keys are reported on stderr and the remaining keys are
still printed.

| Code | Meaning |
| --- | --- |
| 0 | every requested key was found |
| 1 | the file could not be read or parsed |
| 2 | no file or no key was given |
| 3 | at least one key was missing |

## How it works

`src/parser.rs` reads the file line by line into a `Value` tree: tables become
maps, and strings, integers, floats, booleans and arrays become leaves.
`src/lookup.rs` then walks the dotted path through that tree, using numeric
segments as array indices. `src/main.rs` is a thin wrapper that prints
`key = value (type)` for each argument and keeps the worst exit code.

## Supported TOML subset

- comments with `#`, outside strings
- `[table]` headers and dotted keys
- basic strings with `\n` and `\t` escapes
- integers, floats, booleans and single line arrays

Arrays of tables (`[[name]]`) and multi line strings are rejected with a line
number instead of being silently ignored.

## Development

```
cargo test
cargo clippy --all-targets
```

The unit tests live next to the code in `src/parser.rs` and `src/lookup.rs`.

## Layout

- `src/main.rs` command line entry point
- `src/parser.rs` line oriented parser and its tests
- `src/lookup.rs` dotted key resolution and its tests

## License

MIT, see `LICENSE`.
