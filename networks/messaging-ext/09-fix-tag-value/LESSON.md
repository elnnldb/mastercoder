# 09 — FIX tag=value

Host-testable messaging-ext **core** (authorized lab / interop only). Specs are industry references.

## Mental model

SOH-separated FIX fields.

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

- `09-01` — SOH parse (`lab_09_01_soh_parse`)
- `09-02` — Required tags (`lab_09_02_required_tags`)

```bash
make lab 09-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** FIX Trading Community tag=value
- See also track [REFERENCES.md](../REFERENCES.md)
