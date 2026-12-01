# Capstones

| Project | Proves | Depends |
|---------|--------|---------|
| [`password-vault-kdf`](./password-vault-kdf/BRIEF.md) | Derive verifier with scrypt/PBKDF2 | 03, 04, 11 |
| [`signed-manifest`](./signed-manifest/BRIEF.md) | Hash file list + HMAC or toy-sign teaching seal. | 01, 02, 07 |
| [`aead-file-box`](./aead-file-box/BRIEF.md) | Seal/open files via AEAD interface with unique nonces. | 05, 06, 12 |
| [`nonce-policy-lib`](./nonce-policy-lib/BRIEF.md) | API that refuses reuse | 06, 13 |
| [`envelope-kms-sketch`](./envelope-kms-sketch/BRIEF.md) | DEK encrypt data | 15, 10 |
| [`tls-state-diagram`](./tls-state-diagram/BRIEF.md) | Document + test TLS state machine transitions. | 09, 14 |

## Definition of expert

All labs green, teach checkpoints, ≥3 capstones — including one AEAD/nonce and one KMS/envelope.
