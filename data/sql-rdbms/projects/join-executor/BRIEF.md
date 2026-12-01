# join-executor

## Goal

Nested-loop + hash join over toy relations with equality predicates

## Run

```bash
cd projects/join-executor
cargo test
```

Host-only sketches — no live Postgres / network DB.

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Nested-loop equijoin matches hash join results
- [ ] Empty outer/inner edge cases
- [ ] Host-only in-memory relations — no Postgres

## Depends

Modules 01, 03.
