# parser-bench-harness

## Goal

Correctness suite + throughput floor gate for a tiny parse function.

## Run

```bash
cd projects/parser-bench-harness
cargo test
```

## Acceptance

- [x] Tests with `cargo test`
- [x] Gate green only if suite + floor pass
- [x] Fail-closed on suite miss

## Depends

Module 16.
