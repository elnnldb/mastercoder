# jwt-gate-sim

## Goal

Bearer + structural JWT/exp gate (no crypto verify)

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Authorization Bearer extraction
- [ ] Three-segment JWT split
- [ ] Payload `exp` parse + expiry vs `now`
- [ ] Fail-closed on malformed/expired
- [ ] **No** full JWS/JWKS crypto required

## Depends

Module 05.
