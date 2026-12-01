# Start here

Goal: **hardcore mastery** of **Vault / secret store / HSM / Secure Element** concepts — secret vs key vs cert, KV versioning, leases/TTL, dynamic credentials, ACL policy, transit encrypt/sign envelopes, PKCS#11 session mental model, HSM key attributes & wrap, Secure Element APDU framing, SE key-slot lifecycle, attestation evidence fields, rotation dual-write windows, break-glass audit, and secret zeroize + CI scan gates — learn the hard way in Rust.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Ethics (read first)

This track is **DEFENSIVE / CORRECT-USE ONLY**.

**Never:** key extraction attacks, side-channel exploits, HSM/SE bypass, unwrap-to-exfil recipes, Vault/auth bypass cookbooks, or production exploit tooling.

**Always:** lease/TTL gates, policy ACLs, wrap/unwrap as opaque envelopes, PKCS#11 *mental model* API surface, SE APDU catalog sketches, attestation fields as data, rotation dual-write, break-glass + mandatory audit, zeroize-on-drop. Host-testable sketches — **no real Vault/HSM hardware required**.

Product names (e.g. HashiCorp Vault) are **industry references**, not lock-in. Companion: [`../crypto/`](../crypto/), [`../controls/`](../controls/), [`../secure-sdlc/`](../secure-sdlc/).

## Session 1

```bash
cd mastercoder/security/secrets-hsm
make lab 00-01
# or: cargo test -p m00_secrets_mindset --lib
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-secrets-mindset/LESSON.md`
3. Study and re-type `00-01` / next lab
4. Mark `progress/TRACK.md` only when you can teach it

## Path

```
00–04   mindset → KV store → lease/TTL → dynamic creds → ACL policy
05–09   transit encrypt/sign → PKCS#11 session → attributes → wrap/unwrap
10–15   SE APDU → SE slots → attestation → rotation → break-glass → zeroize/CI
projects/  proof
```

## Next action

Open `00-secrets-mindset/src/lab_00_01_secret_vs_key_vs_cert.rs`, run `make lab 00-01`, blank and rebuild.
