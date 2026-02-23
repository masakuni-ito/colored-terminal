# AGENTS.md

## Context and constraints

This repository implements a Rust CLI command named `ct` that:

- reads text from stdin (pipe input),
- matches text by regex patterns,
- colorizes matched ranges using terminal true-color ANSI escape sequences,
- and writes the result to stdout.

The CLI supports:

- `--config <JSON string>`
- `--config-file <JSON file path>`

Config format:

```json
[
  {
    "target": "regex pattern",
    "color": "#RRGGBB",
    "flags": ["i", "DOTALL"]
  }
]
```

Multiple rules are allowed. Rule priority is top-first.
`flags` is optional and accepts multiple entries.
Each entry can be either:
- one-char inline flag: `i`, `m`, `s`, `R`, `U`, `u`, `x`
- uppercase formal name: `CASE_INSENSITIVE`, `MULTILINE`, `DOTALL`, `CRLF`, `UNGREEDY`, `UNICODE`, `IGNORE_WHITESPACE`

## Design policy

Use a Clean Architecture-like structure:

- `domain`: core entities and errors
- `application`: use cases and abstraction ports
- `infrastructure`: adapters (JSON parsing and regex coloring)
- `presentation`: CLI adapter (`clap`)

## Testing policy

- Keep integration tests under `tests/`
- Cover boundary cases (invalid regex, invalid color, overlap priority, empty rules, file config loading)
- Ensure `cargo test` completes successfully
