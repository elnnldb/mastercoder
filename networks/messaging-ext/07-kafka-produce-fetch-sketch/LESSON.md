# 07 — Kafka produce/fetch sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable messaging-ext **core** (authorized lab / interop only). Specs are industry references.

## Mental model

API key / correlation id / topic-partition.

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

- `07-01` — Request header (`lab_07_01_request_header`)
- `07-02` — Topic-partition (`lab_07_02_topic_partition`)

```bash
make lab 07-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Kafka protocol guide (wire sketch)
- See also track [REFERENCES.md](../REFERENCES.md)
