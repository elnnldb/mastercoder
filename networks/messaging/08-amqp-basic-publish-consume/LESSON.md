# 08 — AMQP publish/consume

Host-testable messaging **core** (authorized lab / interop only). Specs are industry references.

## Mental model

Routing key publish + consume ack (deeper than protocols track).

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

- `08-01` — Routing key publish (`lab_08_01_routing_key_publish`)
- `08-02` — Consume + ack (`lab_08_02_consume_ack`)

```bash
make lab 08-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** OASIS AMQP 1.0 publish/consume + ack
- See also track [REFERENCES.md](../REFERENCES.md)
