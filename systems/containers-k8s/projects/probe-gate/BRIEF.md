# probe-gate

## Goal

Evaluate liveness/readiness probes with delay/threshold

## Acceptance

- [ ] Tests with `cargo test`
- [ ] initialDelaySeconds gate
- [ ] failureThreshold counting
- [ ] Liveness → restart signal
- [ ] Readiness → traffic gate
- [ ] **No** live cluster / Docker daemon required

## Depends

Module 04.
