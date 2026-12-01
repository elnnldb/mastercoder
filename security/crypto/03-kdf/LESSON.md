# 03 — KDF / password

## Mental model

```
Slow KDFs harden password verifiers; salts are mandatory.
```

## Rules that matter

1. PBKDF2 via `ring`; scrypt via the `scrypt` crate (test params are tiny).
2. Prefer Argon2id / vetted libs with audited parameters in production.
3. Teaching stubs carry **NOT FOR PROD** warnings.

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

- `03-01` / `03-02` — see `src/lab_*.rs`

```bash
make lab 03-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What asset does this module protect?
2. What fails if you skip authentication?
3. Why is a teaching cipher unsafe in production?

## Standards

- Primary: RFC 8018 (PBKDF2), RFC 7914 (scrypt), RFC 5869 (HKDF)
- Full map: [REFERENCES.md](../REFERENCES.md)
