# license-compat-checker

## Goal

SPDX express parse + pairwise conflict detect report

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Parse simple `OR` / `AND` SPDX expressions
- [ ] Detect known conflict pairs (e.g. GPL-3.0-only vs Proprietary)
- [ ] Emit Compatible / Conflict / Unknown summary
- [ ] Defensive / compliance / fail-closed IP gates only — no piracy or license-laundering kits
- [ ] Host-testable sketches — fixtures/mocks only

## Depends

Modules 02.
