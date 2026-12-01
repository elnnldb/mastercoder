# 02 — MAC / HMAC

## Mental model

```
HMAC provides authenticity with a key; compare in constant time.
```

## Rules that matter

1. Verify tags with constant-time compare (`ring::constant_time`).
2. Prefer vetted libraries for production.
3. Teaching stubs carry **NOT FOR PROD** warnings.

## Diagram

```text
  message ║ key
       │
       ▼
  HMAC / MAC ──► tag
       │
  verify: recompute + const-time compare
```

## Labs

- `02-01` / `02-02` — see `src/lab_*.rs`

```bash
make lab 02-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What asset does this module protect?
2. What fails if you skip authentication?
3. Why is a teaching cipher unsafe in production?

## Standards

- Primary: FIPS 198-1 / RFC 2104 (HMAC)
- Full map: [REFERENCES.md](../REFERENCES.md)
