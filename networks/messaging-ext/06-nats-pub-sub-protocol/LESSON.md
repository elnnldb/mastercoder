# 06 — NATS pub/sub protocol

Host-testable messaging-ext **core** (authorized lab / interop only). Specs are industry references.

## Mental model

PUB/SUB/MSG/PING lines.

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

- `06-01` — PUB/SUB lines (`lab_06_01_pub_sub_lines`)
- `06-02` — MSG/PING lines (`lab_06_02_msg_ping_lines`)

```bash
make lab 06-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** NATS protocol line framing
- See also track [REFERENCES.md](../REFERENCES.md)
