# 03 — ICE connectivity check sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

**DEFENSIVE / INTEROP ONLY — host-testable WebRTC protocol sketches. No crypto forge, call interception abuse, or unauthorized media capture.**

Connectivity checks probe pairs; a succeeded pair can be nominated for media.

## Mental model

nominated pair

## Diagram

```text
  local × remote pairs
        │
        ▼
  check: Waiting → InProgress → Succeeded/Failed
        │
        ▼
  nominate Succeeded pair
```

## Labs

- `03-01` — Check pair (`lab_03_01_check_pair`)
- `03-02` — Nominated pair (`lab_03_02_nominated_pair`)

```bash
make lab 03-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary?

## Standards

- **PRIMARY:** RFC 8445 ICE — connectivity checks / nomination
- See also track [REFERENCES.md](../REFERENCES.md)
