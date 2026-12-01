# 11 — Webhook signed delivery

Host-testable messaging **core** (authorized lab / interop only). Specs are industry references.

## Mental model

HMAC header sketch (RFC 2104) + retry schedule.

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

- `11-01` — HMAC header sketch (`lab_11_01_hmac_header_sketch`)
- `11-02` — Retry schedule (`lab_11_02_retry_schedule`)

```bash
make lab 11-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** RFC 2104 HMAC; webhook delivery practice
- See also track [REFERENCES.md](../REFERENCES.md)
