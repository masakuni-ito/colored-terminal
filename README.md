# ct

`ct` is a CLI command that reads text from stdin, applies regex-based color rules, and writes the colorized text to stdout.

## Requirements implemented

- Rust project created with Cargo in this directory
- CLI implemented with `clap`
- Command name is `ct`
- `--config` accepts JSON string
- `--config-file` accepts a JSON file path
- Rule format supports multiple entries, and upper rules take priority
- Architecture split by Clean Architecture-style layers
- Boundary-focused tests are under `tests/`

## Config format

Use a JSON array:

```json
[
  {
    "target": "regex pattern",
    "color": "#RRGGBB",
    "flags": ["i", "DOTALL"]
  },
  {
    "target": "another pattern",
    "color": "#00FF00"
  }
]
```

Priority is top-to-bottom in the array (first rule wins on overlaps).
`flags` is optional and accepts multiple entries.
Each entry can be either:
- one-char inline flag: `i`, `m`, `s`, `R`, `U`, `u`, `x`
- uppercase formal name: `CASE_INSENSITIVE`, `MULTILINE`, `DOTALL`, `CRLF`, `UNGREEDY`, `UNICODE`, `IGNORE_WHITESPACE`

## Usage

Inline config:

```bash
echo "error warn info" | ct --config '[{"target":"error","color":"#FF0000"},{"target":"warn","color":"#FFA500"}]'
```

File config:

```bash
echo "foobar" | ct --config-file ./rules.json
```

Both can be used together. Rules from `--config` are applied first, then rules from `--config-file`.

## Architecture

- `src/domain`: entities and domain errors
- `src/application`: use case and ports (traits)
- `src/infrastructure`: JSON config loader and regex-based highlighter
- `src/presentation`: CLI parsing
- `src/lib.rs`: application composition and stdin/stdout orchestration
- `src/main.rs`: process entrypoint

## Test

```bash
cargo test
```
