# 06 — RTCP RR sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

**DEFENSIVE / INTEROP ONLY — host-testable WebRTC protocol sketches. No crypto forge, call interception abuse, or unauthorized media capture.**

Receiver Reports carry fraction lost — a primary congestion/quality signal.

## Mental model

fraction lost

## Diagram

```text
  RTCP RR
        ├─ SSRC
        └─ fraction_lost (8-bit / 256)
              │
              ▼
         loss_ratio
```

## Labs

- `06-01` — Fraction lost (`lab_06_01_fraction_lost`)
- `06-02` — RR sketch (`lab_06_02_rtcp_rr_sketch`)

```bash
make lab 06-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary?

## Standards

- **PRIMARY:** RFC 3550 RTP — RTCP RR
- See also track [REFERENCES.md](../REFERENCES.md)
