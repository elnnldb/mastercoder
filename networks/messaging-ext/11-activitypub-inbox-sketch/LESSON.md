# 11 — ActivityPub inbox


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable messaging-ext **core** (authorized lab / interop only). Specs are industry references.

## Mental model

Create/Note addressing.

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

- `11-01` — Create/Note (`lab_11_01_create_note`)
- `11-02` — Inbox addressing (`lab_11_02_inbox_addressing`)

```bash
make lab 11-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** ActivityPub W3C Create/Note
- See also track [REFERENCES.md](../REFERENCES.md)
