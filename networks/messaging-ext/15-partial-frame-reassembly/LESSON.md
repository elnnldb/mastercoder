# 15 — Partial frame reassembly

Host-testable messaging-ext **core** (authorized lab / interop only). Specs are industry references.

## Mental model

need-more-bytes across protocols.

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

- `15-01` — Need-more-bytes (`lab_15_01_need_more_bytes`)
- `15-02` — Multi-chunk reassembly (`lab_15_02_multi_chunk_reassembly`)

```bash
make lab 15-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Stream framing / need-more-bytes (multi-protocol)
- See also track [REFERENCES.md](../REFERENCES.md)
