# pkcs11-session-lab

## Goal

PKCS#11 open/login/find-key + attribute gates

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Defensive / correct-use only — no key extraction, side-channel, or bypass
- [ ] Host-testable sketches — no real Vault/HSM/SE hardware required
- [ ] Ethics: leases, policy, envelopes, sessions, APDU catalogs, audit, zeroize

## Depends

Modules 07, 08, 09.
