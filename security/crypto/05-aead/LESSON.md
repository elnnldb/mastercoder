# 05 — Symmetric AEAD sketch

## Mental model

```
AEAD = encrypt + authenticate. Teaching XOR+HMAC is NOT FOR PROD.
```

## Rules that matter

1. Depend on seal/open interface — not a specific cipher.
2. Production: AES-GCM / ChaCha20-Poly1305 via `ring` or OS TLS stacks.
3. Teaching stubs carry **NOT FOR PROD** warnings.

## Diagram

```text
  key + nonce + AAD + plaintext
              │
              ▼
         AEAD seal ──► ciphertext ║ tag
              │
         open / verify ──► plaintext or FAIL
```

## Labs

- `05-01` / `05-02` — see `src/lab_*.rs`

```bash
make lab 05-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What asset does this module protect?
2. What fails if you skip authentication?
3. Why is a teaching cipher unsafe in production?

## Standards

- Primary: RFC 5116 (AEAD) / RFC 8439 (ChaCha20-Poly1305)
- Full map: [REFERENCES.md](../REFERENCES.md)
