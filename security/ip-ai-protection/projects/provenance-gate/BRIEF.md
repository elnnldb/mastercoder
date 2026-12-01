# provenance-gate

## Goal

Dataset license records → fail-closed train allow/deny

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Validate dataset name / SPDX id / source URI
- [ ] Deny train when empty set, invalid record, or `allows_training=false`
- [ ] Allow train only when all records valid and training-allowed
- [ ] Defensive / compliance / fail-closed IP gates only — no train-on-anything recipes
- [ ] Host-testable sketches — fixtures/mocks only

## Depends

Modules 01.
