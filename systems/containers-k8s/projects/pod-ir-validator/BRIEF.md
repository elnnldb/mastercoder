# pod-ir-validator

## Goal

Validate PodSpec IR: unique container names, ports, env keys

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Unique container names
- [ ] Port host/container range checks
- [ ] Env key uniqueness
- [ ] Fail-closed on empty containers
- [ ] **No** live cluster / Docker daemon required

## Depends

Module 03.
