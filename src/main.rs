use std::fmt::Display;

use chrono::{DateTime, Utc};
use clap::Parser;

#[derive(Parser)]
#[command(about = "Append a timestamped work-log entry to stdout")]
struct Args {
    /// RFC-3339 timestamp (defaults to now)
    #[arg(short, long, value_parser = parse_timestamp)]
    timestamp: Option<DateTime<Utc>>,

    /// Jira ticket, e.g. [PODAC-131]. Use "None" if no ticket.
    ticket: String,

    /// Plaintext summary of action taken
    #[arg(num_args = 1..)]
    summary: Vec<String>,
}

fn parse_timestamp(s: &str) -> Result<DateTime<Utc>, String> {
    DateTime::parse_from_rfc3339(s)
        .map(Into::into)
        .map_err(|_| format!("'{s}' is not a valid RFC-3339 timestamp (e.g. 2026-03-25T14:32:00Z)"))
}

struct LogEntry {
    timestamp: DateTime<Utc>,
    ticket: String,
    summary: String,
}

impl LogEntry {
    fn new(timestamp: Option<DateTime<Utc>>, ticket: &str, summary: &str) -> Self {
        Self {
            timestamp: timestamp.unwrap_or_else(Utc::now),
            ticket: ticket.to_string(),
            summary: summary.to_string(),
        }
    }
}

impl Display for LogEntry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}  {:<12}  {}",
            self.timestamp.format("%Y-%m-%d %H:%M"),
            self.ticket,
            self.summary
        )
    }
}

fn main() {
    let args = Args::parse();
    let summary = args.summary.join(" ");
    let entry = LogEntry::new(args.timestamp, &args.ticket, &summary);
    println!("{entry}");
}
