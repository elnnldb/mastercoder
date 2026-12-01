# 11 — DataChannel SCTP sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

**DEFENSIVE / INTEROP ONLY — host-testable WebRTC protocol sketches. No crypto forge, call interception abuse, or unauthorized media capture.**

DataChannels ride SCTP with a label and ordered/unordered delivery flag.

## Mental model

label/ordered

## Diagram

```text
  DataChannel
        ├─ label (non-empty)
        └─ ordered: true|false
              │
              ▼
         SCTP association
```

## Labs

- `11-01` — Label (`lab_11_01_dc_label`)
- `11-02` — Ordered flag (`lab_11_02_dc_ordered`)

```bash
make lab 11-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary?

## Standards

- **PRIMARY:** WebRTC DataChannel / SCTP concepts
- See also track [REFERENCES.md](../REFERENCES.md)
