# Progress tracker

Mark `[x]` when green **and** you can explain without looking.

## 00 — Threat model
- [ ] 00-01 Assets & attackers
- [ ] 00-02 Crypto goal matrix

## 01 — Hashing / integrity
- [ ] 01-01 SHA-256 digest
- [ ] 01-02 Streaming hash

## 02 — MAC / HMAC
- [ ] 02-01 HMAC-SHA256 tag
- [ ] 02-02 Constant-time verify gate

## 03 — KDF / password
- [ ] 03-01 PBKDF2 derive
- [ ] 03-02 scrypt derive

## 04 — RNG / secrets
- [ ] 04-01 Token generate
- [ ] 04-02 URL-safe secret

## 05 — Symmetric AEAD sketch
- [ ] 05-01 AEAD interface
- [ ] 05-02 Teaching HMAC+XOR seal

## 06 — Nonce / IV misuse
- [ ] 06-01 Unique nonce policy
- [ ] 06-02 Reuse detector

## 07 — Asymmetric sign/verify
- [ ] 07-01 Toy RSA keygen tiny
- [ ] 07-02 Sign/verify teaching

## 08 — Certs / PKI sketch
- [ ] 08-01 PEM header parse
- [ ] 08-02 Chain order check

## 09 — TLS handshake model
- [ ] 09-01 State transitions
- [ ] 09-02 Transcript accumulate

## 10 — Key lifecycle
- [ ] 10-01 Rotation window
- [ ] 10-02 Revoke + dual verify

## 11 — Side-channel awareness
- [ ] 11-01 Constant-time compare
- [ ] 11-02 Leaky == demo guard

## 12 — XP / testing oracles
- [ ] 12-01 Round-trip property
- [ ] 12-02 Tamper reject

## 13 — Production issues
- [ ] 13-01 Redact secrets
- [ ] 13-02 Clock skew + CSPRNG fail-closed

## 14 — Secure protocols
- [ ] 14-01 Domain separation
- [ ] 14-02 Transcript hash

## 15 — HSM / KMS sketch
- [ ] 15-01 Envelope wrap
- [ ] 15-02 DEK unwrap flow

## 16 — ECDSA P-256 (`ring`)
- [ ] 16-01 P-256 keygen + pubkey export
- [ ] 16-02 P-256 sign / verify

## 17 — Ed25519 (`ring`)
- [ ] 17-01 Ed25519 keygen + pubkey export
- [ ] 17-02 Ed25519 sign / verify

## 18 — X25519 ECDH + HKDF (`ring`)
- [ ] 18-01 X25519 ephemeral agreement
- [ ] 18-02 HKDF derive from shared secret

## 19 — ECC threat model
- [ ] 19-01 Curve choice matrix
- [ ] 19-02 Pubkey checklist + misuse awareness

## Capstones
- [ ] password-vault-kdf
- [ ] signed-manifest
- [ ] aead-file-box
- [ ] nonce-policy-lib
- [ ] envelope-kms-sketch
- [ ] tls-state-diagram
