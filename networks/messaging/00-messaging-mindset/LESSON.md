# 00 — Messaging mindset

Host-testable messaging **core** (authorized lab / interop only). Specs are industry references.

## Mental model

Store-and-forward vs pub/sub vs SMSC placement.

## Diagram

```text
  producer
       │
       ▼
  broker / SMSC / MTA
       │
       ▼
  consumer / handset / MDA
```

## Labs

- `00-01` — Store-forward vs pub/sub vs SMSC (`lab_00_01_store_forward_pubsub_smsc`)
- `00-02` — Delivery semantics (`lab_00_02_delivery_semantics`)

```bash
make lab 00-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Store-and-forward / pub-sub / SMSC industry practice
- See also track [REFERENCES.md](../REFERENCES.md)
