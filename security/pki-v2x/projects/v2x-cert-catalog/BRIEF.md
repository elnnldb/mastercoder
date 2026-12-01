# v2x-cert-catalog

## Goal

1609.2 / ETSI enrollment vs authz field catalog

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Defensive / validate / fail-closed only — no key extraction, CA compromise, cert forgery, or V2X misbehavior attacks
- [ ] Host-testable sketches — synthetic DER/hex fixtures only; no live CA/RSU
- [ ] Ethics: trust pin, path/policy gates, revocation structures, opaque PSE linkage, distrust

## Depends

Modules 09, 10, 11.
