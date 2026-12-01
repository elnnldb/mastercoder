# jwt-validator

## Goal

JWT structure + alg allowlist + iss/aud/exp/sub fail-closed

## Run

```bash
cd projects/jwt-validator
cargo test
```

Host-testable sketches — no real IdP or FIDO hardware. Test-only HMAC secret.

## Acceptance

- [x] Tests with `cargo test`
- [x] Defensive / gates / validate / fail-closed / lifecycle only — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass
- [x] Host-testable sketches — no real IdP or FIDO hardware
- [x] Ethics: least privilege, claim/scope gates, token lifecycle, ceremony fields, posture/assurance, access review

## Depends

Modules 04, 05.
