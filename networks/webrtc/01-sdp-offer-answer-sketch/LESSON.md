# 01 — SDP offer/answer sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

**DEFENSIVE / INTEROP ONLY — host-testable WebRTC protocol sketches. No crypto forge, call interception abuse, or unauthorized media capture.**

JSEP session descriptions carry type (offer/answer/…) plus an SDP blob.

## Mental model

type/sdp fields

## Diagram

```text
  createOffer / createAnswer
        │
        ▼
  SessionDescription { type, sdp }
        │
        ▼
  setLocal / setRemote
```

## Labs

- `01-01` — SDP type field (`lab_01_01_sdp_type`)
- `01-02` — SDP fields validate (`lab_01_02_sdp_fields`)

```bash
make lab 01-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary?

## Standards

- **PRIMARY:** RFC 8829 JSEP
- See also track [REFERENCES.md](../REFERENCES.md)
