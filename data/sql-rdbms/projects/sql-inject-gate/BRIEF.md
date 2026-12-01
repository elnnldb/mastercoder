# sql-inject-gate

## Goal

Defensive query builder: parameterize OK, string-concat of untrusted input rejected

## Run

```bash
cd projects/sql-inject-gate
cargo test
```

Host-only sketches — no live Postgres / network DB.

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Prepared + bound params accepted
- [ ] Concatenated untrusted fragments rejected
- [ ] DEFENSE ONLY — no SQLi attack payloads or exploit kits

## Depends

Module 13.
