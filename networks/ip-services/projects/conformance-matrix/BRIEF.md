# conformance-matrix

## Goal

RFC coverage checklist → pass/fail gate

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Rows for RFCs 792/1035/4034/2131/8415/5905/4271/3416/7042/2328
- [ ] coverage_ratio == 1.0 required
- [ ] caps_enabled + goldens_green + no_amp_pocs
- [ ] Gate::Pass / Gate::Fail
- [ ] Host-only

## Depends

Module 15.
