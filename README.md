# Support Ticket Summary

A small Rust command-line tool that summarizes support ticket exports by category and priority. It runs locally and requires no third-party Rust packages.

## Run

Install Rust and Cargo, then run:

```sh
cargo run -- tickets.tsv
```

Provide a UTF-8, tab-separated file with the columns `category` and `priority`, separated by a tab. Each following line represents one ticket. Use `low`, `medium`, or `high` for priority. Blank lines are skipped, priorities are case-insensitive, and category names are grouped as written after trimming whitespace. Invalid rows produce a line-numbered error.

## Test

```sh
cargo test
```

## الرخصة

[MIT](LICENSE)

