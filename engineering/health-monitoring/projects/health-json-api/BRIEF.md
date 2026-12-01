# health-json-api

## Goal

Aggregate deps into status/checks[] (no silent omit)

## Run

```bash
cd projects/health-json-api
cargo test
```

## Acceptance

- [x] Tests with `cargo test`
- [x] Fail-critical vs fail-any policies
- [x] Failed checks always present in payload
- [x] FIDELITY: IR string sketch, not a full HTTP stack

## Depends

Modules 04, 05.
