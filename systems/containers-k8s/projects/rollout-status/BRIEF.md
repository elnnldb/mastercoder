# rollout-status

## Goal

Gate delivery on Deployment rollout status

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Track updated vs available
- [ ] Progress deadline style gate
- [ ] Steady-state Ready
- [ ] Fail when unavailable > 0 mid-steady check
- [ ] **No** live cluster / Docker daemon required

## Depends

Module 15.
