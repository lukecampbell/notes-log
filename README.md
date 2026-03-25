# notes-log

A minimal CLI tool that formats a timestamped work-log entry and writes it to stdout. Pipe or redirect the output to append entries to a plain-text log file.

## Installation

```sh
cargo install --path .
```

## Usage

```
notes-log [OPTIONS] <TICKET> [SUMMARY]...
```

| Argument | Description |
|---|---|
| `TICKET` | Jira ticket identifier, e.g. `[PODAC-131]`. Use `None` if there is no associated ticket. |
| `SUMMARY` | One or more words describing the work done. |

| Option | Description |
|---|---|
| `-t, --timestamp <TIMESTAMP>` | RFC-3339 timestamp to use instead of the current time. |

### Example

```sh
$ notes-log [PODAC-131] Reviewed pull request and left comments
2026-03-25 14:32  [PODAC-131]   Reviewed pull request and left comments

# Append to a log file
$ notes-log [PODAC-131] Reviewed pull request and left comments >> work.log
```

### Output format

```
YYYY-MM-DD HH:MM  <ticket, padded to 12 chars>  <summary>
```

## License

MIT — see [LICENSE](LICENSE).
