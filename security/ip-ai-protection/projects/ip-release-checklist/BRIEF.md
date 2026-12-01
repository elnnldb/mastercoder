# ip-release-checklist

## Goal

Required IP checklist → Ship or Block

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Required items include license_compat, training_provenance, output_filter, trade_secret_egress, model_card_restrictions, attribution_sbom
- [ ] Report missing items
- [ ] Ship only when checklist complete; otherwise Block (fail-closed)
- [ ] Defensive / compliance / fail-closed IP gates only — no skip-review “just ship”
- [ ] Host-testable sketches — fixtures/mocks only

## Depends

Modules 16 (also exercises 01–02, 05, 09, 04, 12 concepts).
