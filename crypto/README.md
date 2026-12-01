# Crypto Master — applied cryptography for engineers

**Defensive / correct-use only.** Choose the right primitive, avoid nonce/IV misuse,
constant-time compare, KDFs, AEAD interfaces, TLS mental model, key lifecycle.
Never crack production crypto, ransomware, or bypasses.

Language: **Python 3** + stdlib (`hashlib`, `hmac`, `secrets`). Teaching stubs are
clearly labeled **NOT FOR PRODUCTION**.

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)

```bash
cd mastercoder/crypto
make venv                       # once — .venv + pytest
make test                       # all labs
make lab 00                     # one module
./scripts/run-lab.sh 00-01      # one lab
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Threat model](./00-threat-model-crypto/) | Assets, attackers, crypto goals |
| 01 | [Hashing / integrity](./01-hashing-integrity/) | SHA-2/3; collision vs preimage |
| 02 | [MAC / HMAC](./02-mac-hmac/) | Authenticity; compare digest |
| 03 | [KDF / password](./03-kdf-password/) | scrypt / PBKDF2 via hashlib |
| 04 | [RNG / secrets](./04-rng-secrets/) | secrets module; token hygiene |
| 05 | [Symmetric AEAD sketch](./05-symmetric-aead-sketch/) | AEAD interface; teaching HMAC+XOR |
| 06 | [Nonce / IV misuse](./06-nonce-iv-misuse/) | Detect reuse; unique nonces |
| 07 | [Asymmetric sign/verify](./07-asymmetric-sign-verify/) | Toy RSA teaching + hashlib |
| 08 | [Certs / PKI sketch](./08-certs-pki-sketch/) | PEM headers; chain mental model |
| 09 | [TLS handshake model](./09-tls-handshake-mental-model/) | State machine sketch |
| 10 | [Key lifecycle](./10-key-lifecycle-rotation/) | Rotate, revoke, dual-key window |
| 11 | [Side-channel awareness](./11-sidechannel-awareness/) | Constant-time compare |
| 12 | [XP / testing oracles](./12-xp-testing-oracles/) | decrypt∘encrypt property |
| 13 | [Production issues](./13-production-issues/) | Keys in logs, RNG fail, clock skew |
| 14 | [Secure protocol design](./14-secure-protocols-design/) | Transcript hash; domain separation |
| 15 | [HSM / KMS sketch](./15-delivery-hsm-kms-sketch/) | Envelope encryption |

## Capstones

See [`projects/`](./projects/).

## Rules

- Correct use > clever crypto. Prefer stdlib / vetted libraries for real systems.
- Teaching ciphers are labeled **NOT FOR PROD** and use tiny parameters.
- Never log secrets. Wipe or scope keys tightly.
- `hmac.compare_digest` for authenticators — not `==`.
