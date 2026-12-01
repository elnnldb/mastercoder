# trade-secret-egress

## Goal

Secret-pattern scan + destination allowlist egress

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Detect CONFIDENTIAL / TRADE SECRET / `TS-` / key-shaped markers
- [ ] Deny egress when secrets present
- [ ] Deny egress when destination not on allowlist
- [ ] Allow only when clean payload + allowlisted destination
- [ ] Defensive / compliance / fail-closed IP gates only — no exfil playbooks
- [ ] Host-testable sketches — fixtures/mocks only

## Depends

Modules 09.
