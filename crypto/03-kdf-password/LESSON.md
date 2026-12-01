# 03 — KDF / password

## Mental model

```
Slow KDFs harden password verifiers; salts are mandatory.
```

## Rules that matter

1. scrypt/PBKDF2 via hashlib.
2. Prefer vetted libraries for production crypto.
3. Teaching stubs carry **NOT FOR PROD** warnings — treat them as mental models.

## Labs

- `03-01` / `03-02` — see files in this folder

```bash
make lab 03
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What asset does this module protect?
2. What fails if you skip authentication?
3. Why is a teaching cipher unsafe in production?
