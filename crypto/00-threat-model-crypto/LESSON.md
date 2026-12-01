# 00 — Threat model for crypto

## Mental model

```
Crypto goals map to threats: eavesdropper, forger, offline cracker.
```

## Rules that matter

1. List assets before picking AES.
2. Prefer vetted libraries for production crypto.
3. Teaching stubs carry **NOT FOR PROD** warnings — treat them as mental models.

## Labs

- `00-01` / `00-02` — see files in this folder

```bash
make lab 00
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What asset does this module protect?
2. What fails if you skip authentication?
3. Why is a teaching cipher unsafe in production?
