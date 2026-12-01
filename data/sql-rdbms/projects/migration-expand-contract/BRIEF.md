# migration-expand-contract

## Goal

Online DDL expand/contract with schema_migrations version gate

## Run

```bash
cd projects/migration-expand-contract
cargo test
```

Host-only sketches — no live Postgres / network DB.

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Add nullable → backfill → NOT NULL / constraint
- [ ] Gate rejects non-monotonic versions
- [ ] Host-only schema state machine

## Depends

Modules 10, 11.
