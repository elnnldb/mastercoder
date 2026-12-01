# se-apdu-parser

## Goal

SELECT/VERIFY APDU framing + slot lifecycle

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Defensive / correct-use only — no key extraction, side-channel, or bypass
- [ ] Host-testable sketches — no real Vault/HSM/SE hardware required
- [ ] Ethics: leases, policy, envelopes, sessions, APDU catalogs, audit, zeroize

## Depends

Modules 10, 11, 12.
