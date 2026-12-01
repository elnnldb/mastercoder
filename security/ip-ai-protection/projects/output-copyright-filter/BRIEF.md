# output-copyright-filter

## Goal

Quote-length + known-phrase chain → PASS/BLOCK

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Block when quoted word run exceeds max
- [ ] Block when output contains a known protected phrase
- [ ] Pass only when both gates clear
- [ ] Defensive / compliance / fail-closed IP gates only — no filter-bypass cookbooks
- [ ] Host-testable sketches — fixtures/mocks only

## Depends

Modules 05.
