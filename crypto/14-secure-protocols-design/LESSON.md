# 14 — Secure protocol design

## Mental model

```
Domain separation + transcript hash bind messages to context.
```

## Rules that matter

1. Prevent cross-protocol attacks.
2. Prefer vetted libraries for production crypto.
3. Teaching stubs carry **NOT FOR PROD** warnings — treat them as mental models.

## Labs

- `14-01` / `14-02` — see files in this folder

```bash
make lab 14
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What asset does this module protect?
2. What fails if you skip authentication?
3. Why is a teaching cipher unsafe in production?
