# 13 — TURN allocate sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

**DEFENSIVE / INTEROP ONLY — host-testable WebRTC protocol sketches. No crypto forge, call interception abuse, or unauthorized media capture.**

TURN Allocate returns a relayed transport address for candidates behind NAT.

## Mental model

relay addr fields

## Diagram

```text
  Allocate request
        │
        ▼
  success? → RelayAddr { ip, port }
        │ fail
        ▼
      no relay
```

## Labs

- `13-01` — Relay addr fields (`lab_13_01_relay_addr`)
- `13-02` — Allocate response (`lab_13_02_turn_allocate`)

```bash
make lab 13-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary?

## Standards

- **PRIMARY:** RFC 8656 TURN (allocate / relay addr concepts)
- See also track [REFERENCES.md](../REFERENCES.md)
