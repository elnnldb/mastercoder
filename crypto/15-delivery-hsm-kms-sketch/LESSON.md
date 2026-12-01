# 15 — HSM / KMS sketch

## Mental model

```
Envelope: KMS wraps DEK; DEK encrypts data.
```

## Rules that matter

1. Keys never leave HSM in ideal model.
2. Prefer vetted libraries for production crypto.
3. Teaching stubs carry **NOT FOR PROD** warnings — treat them as mental models.

## Labs

- `15-01` / `15-02` — see files in this folder

```bash
make lab 15
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What asset does this module protect?
2. What fails if you skip authentication?
3. Why is a teaching cipher unsafe in production?
