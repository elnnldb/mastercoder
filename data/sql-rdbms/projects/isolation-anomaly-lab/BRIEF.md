# isolation-anomaly-lab

## Goal

Classify concurrent histories for dirty / non-repeatable / phantom under RC vs RR

## Run

```bash
cd projects/isolation-anomaly-lab
cargo test
```

Host-only sketches — no live Postgres / network DB.

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Anomaly catalog matching ANSI vocabulary
- [ ] RC allows non-repeatable; RR forbids it (sketch)
- [ ] Host-only schedules — no live transactions server

## Depends

Modules 05, 06.
