# sql-subset-parser

## Goal

SELECT…WHERE subset AST + reject unknown keywords/junk.

## Run

```bash
cd projects/sql-subset-parser
cargo test
```

## Acceptance

- [x] Tests with `cargo test`
- [x] Parse `SELECT cols FROM t [WHERE a = b]`
- [x] Reject JOIN / trailing junk

## Depends

Modules 06, 07.
