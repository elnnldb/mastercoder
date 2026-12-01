# 03 — IMAP FETCH/FLAGS

Host-testable messaging-ext **core** (authorized lab / interop only). Specs are industry references.

## Mental model

FETCH / FLAGS sketch.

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

- `03-01` — FETCH items (`lab_03_01_fetch_items`)
- `03-02` — FLAGS parse (`lab_03_02_flags_parse`)

```bash
make lab 03-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** RFC 3501 IMAP FETCH / FLAGS
- See also track [REFERENCES.md](../REFERENCES.md)
