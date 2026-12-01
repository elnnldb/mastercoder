# 07 — Jitter buffer sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

**DEFENSIVE / INTEROP ONLY — host-testable WebRTC protocol sketches. No crypto forge, call interception abuse, or unauthorized media capture.**

Jitter buffers reorder by sequence and drop late packets past the horizon.

## Mental model

reorder + late drop

## Diagram

```text
  packets arrive (out of order)
        │
        ▼
   insert + sort by seq
        │
        ▼
   late vs next_expected? → DROP
        │ else
        ▼
     playout
```

## Labs

- `07-01` — Reorder (`lab_07_01_jitter_reorder`)
- `07-02` — Late drop (`lab_07_02_late_drop`)

```bash
make lab 07-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary?

## Standards

- **PRIMARY:** RTP jitter buffer industry practice; RFC 3550
- See also track [REFERENCES.md](../REFERENCES.md)
