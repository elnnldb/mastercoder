# csv-roundtrip

## Goal

RFC 4180 fields encode↔parse equality (quoted commas, doubled quotes, CRLF).

## Run

```bash
cd projects/csv-roundtrip
cargo test
```

## Acceptance

- [x] Tests with `cargo test`
- [x] `encode(parse(encode(fields))) == encode(fields)`
- [x] CRLF record terminator

## Depends

Module 05.
