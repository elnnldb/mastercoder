# 14 — Partial PDU reassembly

Host-testable messaging **core** (authorized lab / interop only). Specs are industry references.

## Mental model

need-more-bytes framing by command_length.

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

- `14-01` — Need-more-bytes (`lab_14_01_need_more_bytes`)
- `14-02` — Multi-chunk reassembly (`lab_14_02_multi_chunk_reassembly`)

```bash
make lab 14-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Stream framing / need-more-bytes
- See also track [REFERENCES.md](../REFERENCES.md)
