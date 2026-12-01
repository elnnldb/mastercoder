# 18 — X25519 ECDH + HKDF sketch (via `ring`)

## Mental model

```
X25519 agreement → shared secret bytes → HKDF-SHA256 → session key material.
Never use raw ECDH output as an AEAD key without a KDF + domain separation.
```

## Rules that matter

1. `agree_ephemeral` consumes the private key — one-shot by design.
2. Always feed the shared secret into HKDF (or equivalent) with labels/info.
3. Include peer/public transcript fields in KDF `info` in real protocols (RFC 7748 notes).
4. No custom Curve25519 math for production claims.

## Diagram

```text
  inputs (key, msg, nonce)
       │
       ▼
  primitive
       │
       ▼
  tag / ciphertext / shared secret
```

## Labs

- `18-01` — X25519 ephemeral agreement
- `18-02` — HKDF-SHA256 derive from shared secret

```bash
make lab 18-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. Why must you KDF the ECDH output before using it as a key?
2. What does “ephemeral” guarantee in `EphemeralPrivateKey`?
3. How does `info` provide domain separation in HKDF?

## Standards

- Primary: RFC 7748 (X25519) / RFC 5869 (HKDF)
- Full map: [REFERENCES.md](../REFERENCES.md)
