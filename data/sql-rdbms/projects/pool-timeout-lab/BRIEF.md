# pool-timeout-lab

## Goal

Connection pool with capacity, acquire, release, and acquire timeout

## Run

```bash
cd projects/pool-timeout-lab
cargo test
```

Host-only sketches — no live Postgres / network DB.

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Acquire succeeds under capacity
- [ ] AcquireTimeout when wait exceeds deadline
- [ ] Host-only simulated clocks — no real DB sockets

## Depends

Module 12.
