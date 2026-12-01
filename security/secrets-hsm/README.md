# Secrets / HSM / Secure Element — hardcore **defensive secret lifecycle**

Become expert at **Vault-style secret stores, HSM PKCS#11 mental models, and
Secure Element sketches** in Rust: secret vs key vs cert, never-log hygiene,
path→versioned KV, lease/TTL renew, dynamic short-lived credentials + revoke,
identity→path ACL, transit encrypt/sign envelopes, PKCS#11 open/login/find-key,
sensitive/extractable attribute gates, wrap/unwrap opaque blobs, SE SELECT/VERIFY
APDU framing, SE key-slot lifecycle, attestation quote/measure fields, rotation
dual-write windows, break-glass + mandatory audit, and zeroize-on-drop + CI
secret-scan gates — all host-runnable (`cargo test --workspace --lib`).
**No real Vault/HSM hardware required.**

## Ethics

**DEFENSIVE / CORRECT-USE ONLY.** This track never includes key extraction,
side-channel exploits, HSM/SE bypass, unwrap-to-exfil recipes, or auth bypass
cookbooks.

Content is **correct secret management**: leases, policy, envelopes, session
mental models, attribute gates, APDU catalogs, attestation as data, rotation,
audit, zeroize.

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

Companion: [`../crypto/`](../crypto/), [`../controls/`](../controls/),
[`../secure-sdlc/`](../secure-sdlc/).

```bash
cd mastercoder/security/secrets-hsm
make lab 00-01
cargo test --workspace --lib
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Secrets mindset](./00-secrets-mindset/) | Secret vs key vs cert; never log |
| 01 | [Secret store KV](./01-secret-store-kv/) | Path → versioned secret |
| 02 | [Lease / TTL renew](./02-lease-ttl-renew/) | Expire + renew gate |
| 03 | [Dynamic credentials](./03-dynamic-credentials-sketch/) | Issue + revoke short-lived |
| 04 | [Access policy ACL](./04-access-policy-acl/) | Identity → path capability |
| 05 | [Transit encrypt](./05-transit-encrypt-envelope/) | Encrypt via transit key id |
| 06 | [Transit sign/verify](./06-transit-sign-verify-sketch/) | Sign/verify request structs |
| 07 | [HSM PKCS#11 session](./07-hsm-pkcs11-session/) | Open / login / find-key |
| 08 | [HSM key attributes](./08-hsm-key-attributes/) | Sensitive / extractable gate |
| 09 | [HSM wrap/unwrap](./09-hsm-wrap-unwrap/) | Wrap blob as opaque bytes |
| 10 | [SE APDU sketch](./10-secure-element-apdu-sketch/) | SELECT / VERIFY framing |
| 11 | [SE key slots](./11-se-key-slots-lifecycle/) | Generate / use / retire |
| 12 | [Attestation evidence](./12-attestation-evidence-sketch/) | Quote / measure as data |
| 13 | [Rotation dual-write](./13-rotation-dual-write/) | Old+new active window |
| 14 | [Break-glass audit](./14-break-glass-audit/) | Emergency + mandatory audit |
| 15 | [Delivery zeroize](./15-delivery-secret-zeroize/) | Zeroize-on-drop + CI scan |
| 16 | [Dual-reader brownout](./16-dual-reader-brownout/) | Dual-write + stale reader revoke |

## Rules

- Defensive / correct-use only; no extraction or bypass.
- Host-testable sketches — no real Vault/HSM/SE hardware.
- Wrap/unwrap and APDUs are data/framing models, not attack tools.
- Product names (Vault, etc.) are industry references, not lock-in.

Companion: [`../../networks/card-channels/`](../../networks/card-channels/) (full ISO 7816 / SWP / SPI / UART / GPI channel spine).
