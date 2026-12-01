# transit-envelope

## Goal

Transit encrypt/sign via key id; envelope structs

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Defensive / correct-use only — no key extraction, side-channel, or bypass
- [ ] Host-testable sketches — no real Vault/HSM/SE hardware required
- [ ] Ethics: leases, policy, envelopes, sessions, APDU catalogs, audit, zeroize

## Depends

Modules 05, 06.
