# policy-compiler

## Goal

Compile identity→path ACL rules; deny-by-default

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Defensive / correct-use only — no key extraction, side-channel, or bypass
- [ ] Host-testable sketches — no real Vault/HSM/SE hardware required
- [ ] Ethics: leases, policy, envelopes, sessions, APDU catalogs, audit, zeroize

## Depends

Modules 04.
