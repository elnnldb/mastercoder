# 07 — USSD MAP sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable messaging **core** (authorized lab / interop only). Specs are industry references.

## Mental model

High-level synthetic MAP invoke/return for USSD — no SS7 exploit.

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

- `07-01` — Invoke/return synthetic (`lab_07_01_invoke_return`)
- `07-02` — USSD string / DCS (`lab_07_02_ussd_string_dcs`)

```bash
make lab 07-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** MAP/USSD high-level synthetic (no SS7 exploit)
- See also track [REFERENCES.md](../REFERENCES.md)
