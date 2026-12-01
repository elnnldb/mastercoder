# 07 — Asymmetric sign/verify

## Mental model

```
Toy RSA with tiny primes teaches equations — never use tiny primes in prod.
```

## Rules that matter

1. hash-then-sign teaching.
2. Prefer vetted libraries for production crypto.
3. Teaching stubs carry **NOT FOR PROD** warnings — treat them as mental models.

## Labs

- `07-01` / `07-02` — see files in this folder

```bash
make lab 07
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What asset does this module protect?
2. What fails if you skip authentication?
3. Why is a teaching cipher unsafe in production?
