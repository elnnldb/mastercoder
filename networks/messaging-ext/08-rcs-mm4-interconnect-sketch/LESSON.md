# 08 — RCS/MM4 interconnect


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable messaging-ext **core** (authorized lab / interop only). Specs are industry references.

## Mental model

MM4 forward request fields as data.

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

- `08-01` — MM4 forward fields (`lab_08_01_mm4_forward_fields`)
- `08-02` — Interconnect addressing (`lab_08_02_interconnect_addressing`)

```bash
make lab 08-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** 3GPP RCS / MM4 interconnect concepts
- See also track [REFERENCES.md](../REFERENCES.md)
