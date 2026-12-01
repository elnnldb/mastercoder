# 12 — Idempotency dedup

Host-testable messaging **core** (authorized lab / interop only). Specs are industry references.

## Mental model

message-id dedup window with expiry.

## Diagram

```text
  producer
       │
       ▼
  broker / topic / queue
       │
       ▼
  consumer ack
```

## Labs

- `12-01` — Message-id dedup (`lab_12_01_message_id_dedup`)
- `12-02` — Expire window (`lab_12_02_expire_window`)

```bash
make lab 12-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Idempotent delivery / dedup window practice
- See also track [REFERENCES.md](../REFERENCES.md)
