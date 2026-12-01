# 02 — ICE candidate gather sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

**DEFENSIVE / INTEROP ONLY — host-testable WebRTC protocol sketches. No crypto forge, call interception abuse, or unauthorized media capture.**

ICE candidates carry foundation, component, and priority used during gathering.

## Mental model

foundation/component/priority

## Diagram

```text
  gather candidates
        │
        ▼
  { foundation, component, priority, ip, port }
        │
        ▼
  sort by priority (desc)
```

## Labs

- `02-01` — Foundation/component (`lab_02_01_ice_foundation`)
- `02-02` — Priority order (`lab_02_02_ice_priority`)

```bash
make lab 02-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary?

## Standards

- **PRIMARY:** RFC 8445 ICE
- See also track [REFERENCES.md](../REFERENCES.md)
