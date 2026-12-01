# Crypto Master — applied cryptography for engineers (Rust)

**Defensive / correct-use only.** Choose the right primitive, avoid nonce/IV misuse,
constant-time compare, KDFs, AEAD interfaces, TLS mental model, key lifecycle.
Never crack production crypto, ransomware, or bypasses.

Language: **Rust** (Cargo workspace). Prefer `ring` + light crates (`scrypt`,
`getrandom`). Teaching stubs are clearly labeled **NOT FOR PRODUCTION**.

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

```bash
cd mastercoder/crypto
cargo test --workspace      # or: make test
make lab 00-01              # one lab
./scripts/run-lab.sh 00-01
make lab 00                 # whole module
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Threat model](./00-threat-model/) | Assets, attackers, crypto goals |
| 01 | [Hashing / integrity](./01-hashing/) | SHA-256; collision vs preimage |
| 02 | [MAC / HMAC](./02-mac-hmac/) | Authenticity; constant-time verify |
| 03 | [KDF / password](./03-kdf/) | PBKDF2 (`ring`) / scrypt (tiny test params) |
| 04 | [RNG / secrets](./04-rng/) | CSPRNG; URL-safe tokens |
| 05 | [Symmetric AEAD sketch](./05-aead/) | AEAD trait; teaching HMAC+XOR |
| 06 | [Nonce / IV misuse](./06-nonce-misuse/) | Detect reuse; unique nonces |
| 07 | [Asymmetric sign/verify](./07-sign-verify/) | Toy RSA teaching + SHA-256 |
| 08 | [Certs / PKI sketch](./08-certs-pki-sketch/) | PEM headers; chain mental model |
| 09 | [TLS handshake model](./09-tls-mental-model/) | State machine sketch |
| 10 | [Key lifecycle](./10-key-lifecycle/) | Rotate, revoke, dual-key window |
| 11 | [Side-channel awareness](./11-sidechannel/) | Constant-time compare |
| 12 | [XP / testing oracles](./12-xp-oracles/) | decrypt∘encrypt property |
| 13 | [Production issues](./13-production-issues/) | Keys in logs, RNG fail, clock skew |
| 14 | [Secure protocol design](./14-secure-protocols/) | Transcript hash; domain separation |
| 15 | [HSM / KMS sketch](./15-kms-envelope/) | Envelope encryption |
| 16 | [ECDSA P-256](./16-ecdsa-p256/) | Sign/verify via `ring` (no DIY curves) |
| 17 | [Ed25519](./17-ed25519/) | Sign/verify via `ring` |
| 18 | [X25519 ECDH](./18-x25519-ecdh/) | Agreement + HKDF session derive |
| 19 | [ECC threat model](./19-ecc-threat-model/) | Curve matrix; pubkey/nonce awareness |

## Capstones

See [`projects/`](./projects/).

## Rules

- Correct use > clever crypto. Prefer `ring` / OS TLS for real systems.
- Teaching ciphers are labeled **NOT FOR PROD** and use tiny parameters.
- Never implement custom ECC curve math for production claims — use `ring`.
- Never log secrets. Scope keys tightly.
- Constant-time compare for authenticators — not `==`.
- Always HKDF (or equivalent) after ECDH; never reuse ECDSA nonces.
