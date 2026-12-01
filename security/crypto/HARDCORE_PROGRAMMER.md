# Hardcore programmer alignment — Crypto (Rust)

Not “implement AES.” **Ship systems that use crypto correctly** — threat models,
primitive selection, nonce discipline, KDFs, AEAD, ECC via `ring` (ECDSA P-256,
Ed25519, X25519+HKDF), key lifecycle, side-channel awareness, and envelope
encryption with KMS/HSM mental models. Labs are Rust (`ring` + light crates);
teaching stubs are labeled **NOT FOR PROD**.

| Hardcore trait | How this track trains it |
|----------------|--------------------------|
| Mental models | Confidentiality vs integrity vs authenticity |
| Failure-first | Nonce reuse, RNG failure, key-in-logs |
| Ownership | Key lifecycle, rotation windows, wipe |
| Testability | encrypt/decrypt + sign/verify round-trip oracles |
| Delivery | Envelope encryption; never invent TLS |
| Security | Constant-time compare; domain separation; ECC via `ring` |

## Explicit non-goals

- Breaking production cryptography
- Ransomware, stealers, bypass kits
- Real cryptanalysis challenges as the learning goal
- Replacing vetted libraries with homemade ciphers **or custom curve math** in production
