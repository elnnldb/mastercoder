# 05 — STOMP frame

Host-testable messaging-ext **core** (authorized lab / interop only). Specs are industry references.

## Mental model

CONNECT/SEND/SUBSCRIBE/ACK frames.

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

- `05-01` — CONNECT/SEND (`lab_05_01_connect_send`)
- `05-02` — SUBSCRIBE/ACK (`lab_05_02_subscribe_ack`)

```bash
make lab 05-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** STOMP 1.2 frames
- See also track [REFERENCES.md](../REFERENCES.md)
