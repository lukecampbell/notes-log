# CLAUDE.md

## Commands

```sh
cargo build          # compile
cargo run -- <args>  # run (see usage below)
cargo test           # run tests
cargo clippy         # lint
```

## Usage

```
notes-log [OPTIONS] <TICKET> [SUMMARY]...

Arguments:
  <TICKET>       Jira ticket in square brackets, e.g. [PODAC-131]. Use "None" if no ticket.
  [SUMMARY]...   Plaintext summary of action taken

Options:
  -t, --timestamp <TIMESTAMP>  RFC-3339 timestamp (defaults to current time)
```

Output is a single formatted line: `YYYY-MM-DD HH:MM  <ticket padded to 12>  <summary>`

## Architecture

Single-binary CLI (`src/main.rs`). `Args` (clap derive) → `LogEntry` → `Display` → stdout. No file I/O; the caller is responsible for redirecting/appending output to a log file.

The timestamp argument is validated at parse time via a `value_parser`, so invalid input produces a clean clap-formatted error rather than a panic. See `parse_timestamp` in `main.rs`.

Licensed under MIT — see `LICENSE`.
