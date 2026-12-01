# crl-diff

## Goal

Diff two CRL revoked-serial sets; flag stale thisUpdate

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Defensive / validate / fail-closed only — no key extraction, CA compromise, cert forgery, or V2X misbehavior attacks
- [ ] Host-testable sketches — synthetic DER/hex fixtures only; no live CA/RSU
- [ ] Ethics: trust pin, path/policy gates, revocation structures, opaque PSE linkage, distrust

## Depends

Module 05.
