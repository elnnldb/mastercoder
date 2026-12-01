# webauthn-ceremony-sim

## Goal

Registration + assertion field ceremonies + sign-count gate

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Defensive / gates / validate / fail-closed / lifecycle only — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass
- [ ] Host-testable sketches — no real IdP or FIDO hardware
- [ ] Ethics: least privilege, claim/scope gates, token lifecycle, ceremony fields, posture/assurance, access review

## Depends

Modules 08, 09.
