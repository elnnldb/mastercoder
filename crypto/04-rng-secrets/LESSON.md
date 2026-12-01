# 04 — RNG / secrets

## Mental model

```
Use secrets/os.urandom — never random for security.
```

## Rules that matter

1. Token URL-safe.
2. Prefer vetted libraries for production crypto.
3. Teaching stubs carry **NOT FOR PROD** warnings — treat them as mental models.

## Labs

- `04-01` / `04-02` — see files in this folder

```bash
make lab 04
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What asset does this module protect?
2. What fails if you skip authentication?
3. Why is a teaching cipher unsafe in production?
