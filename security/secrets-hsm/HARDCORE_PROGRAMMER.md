# Hardcore programmer alignment — Secrets / HSM / Secure Element

Not “learn to crack HSMs.” **Own secret-lifecycle and hardware-backed crypto as correct-use systems** — KV versioning, leases, dynamic creds, ACLs, transit envelopes, PKCS#11 sessions, key attributes, wrap blobs, SE APDUs, attestation fields, rotation windows, break-glass audit, zeroize.

## Ethics wall

| Allowed | Forbidden |
|---------|-----------|
| Secret vs key vs cert classification | Key extraction / dump attacks |
| Lease expire + renew gates | Side-channel timing exploits |
| Policy ACL: identity → path capability | Auth / Vault / HSM bypass recipes |
| Transit encrypt/sign request structs (envelope data) | Unwrap-to-exfil how-tos |
| PKCS#11 open/login/find-key *mental model* | Real PKCS#11 exploit tooling |
| Sensitive/extractable attribute gates | Force-extractable flag attacks |
| Wrap/unwrap as opaque byte blobs | SE APDU attack sequences |
| SELECT/VERIFY APDU framing (synthetic) | Secure Element jailbreak steps |
| Attestation quote/measure as data fields | Fake-attestation forgeries for prod abuse |
| Dual-write rotation windows | Skip-audit break-glass |
| Zeroize-on-drop + CI secret-scan gate | Logging live secrets |

## How the pieces fit

```
00 Mindset ──► 01 KV ──► 02 Lease/TTL ──► 03 Dynamic creds ──► 04 ACL
        │
        └──── 05 Transit encrypt ──► 06 Transit sign
                              │
         07 PKCS#11 session ──► 08 Attributes ──► 09 Wrap/unwrap
                              │
         10 SE APDU ──► 11 SE slots ──► 12 Attestation
                              │
         13 Rotation ──► 14 Break-glass ──► 15 Zeroize / CI
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| Classification & hygiene | 00, 15 | Never log secrets; zeroize |
| Store & lease | 01–03 | Versioned KV + TTL renew + revoke |
| Policy | 04 | Identity → path capability |
| Transit / envelope | 05–06, 09 | Encrypt/sign via key id; wrap opaque |
| HSM mental model | 07–08 | Session + attribute gates |
| SE / attestation | 10–12 | APDU framing + slot lifecycle + quote fields |
| Ops / delivery | 13–15 | Dual-write + audit + CI scan |

## Tooling

| Command | Purpose |
|---------|---------|
| `make lab 00-01` | Test one lab filter |
| `./scripts/run-lab.sh 00-01` | Same |
| `make test` / `cargo test --workspace --lib` | All modules |
| `make progress` | TRACK reminder |

## Capstones

See [`projects/README.md`](./projects/README.md).
