# 15 — max PDU; reject policy (never silent truncate)

**AUTHORIZED LAB / NETWORK DEFENSE ONLY — no unauthorized sniffing, no TLS MITM attack kits, no malware C2 weaponization.**

## Mental model

Max PDU caps: reject oversize — never silent truncate.

## Diagram

```text
  frame.len vs max_pdu
       │ <= max ──► Accept
       │ >
       ▼
    Reject(Oversize)   ← never Truncate-and-continue
```

## Labs

- `15-01` — Max PDU length gate (`lab_15_01_max_pdu_cap`)
- `15-02` — Reject oversize; do not truncate (`lab_15_02_reject_not_truncate`)

```bash
make lab 15-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized network defense / lab only)?

## Standards

- **PRIMARY:** Defensive parse caps — reject vs truncate (policy = reject)
- See also track [REFERENCES.md](../REFERENCES.md)
