# 14 — explicit drop-reason counters under backpressure

**AUTHORIZED LAB / NETWORK DEFENSE ONLY — no unauthorized sniffing, no TLS MITM attack kits, no malware C2 weaponization.**

## Mental model

Backpressure: explicit DropReason counters (never silent).

## Diagram

```text
  ingress pressure
       │
       ▼ cannot accept?
  DropReason::{RingFull, Oversize, Truncated, PolicyDeny, …}
       │
       ▼ counters[reason]++
```

## Labs

- `14-01` — DropReason taxonomy (`lab_14_01_drop_reason_enum`)
- `14-02` — Per-reason counter increments (`lab_14_02_drop_counters`)

```bash
make lab 14-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized network defense / lab only)?

## Standards

- **PRIMARY:** Observability practice — explicit drop reasons / counters
- See also track [REFERENCES.md](../REFERENCES.md)
