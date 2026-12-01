# wal-redo-sim

## Goal

Log-before-data store: crash mid-write then redo from checkpoint LSN

## Run

```bash
cd projects/wal-redo-sim
cargo test
```

Host-only sketches — no live Postgres / network DB.

## Acceptance

- [ ] Tests with `cargo test`
- [ ] WAL record before page mutate
- [ ] Recover from checkpoint applies only needed redo
- [ ] Host-only LSN / page map — no real filesystem WAL

## Depends

Modules 08, 09.
