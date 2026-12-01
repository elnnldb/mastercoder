# 04 — DTLS-SRTP policy sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

**DEFENSIVE / INTEROP ONLY — host-testable WebRTC protocol sketches. No crypto forge, call interception abuse, or unauthorized media capture.**

DTLS-SRTP setup policy requires fingerprint fields — labs never forge crypto.

## Mental model

fingerprint fields — no crypto forge

## Diagram

```text
  a=fingerprint:sha-256 …
        │
        ▼
  Fingerprint { algorithm, value }
        │ missing
        ▼
      BLOCK setup
        │ present
        ▼
   ALLOW setup (policy)
```

## Labs

- `04-01` — Fingerprint fields (`lab_04_01_fingerprint_fields`)
- `04-02` — DTLS-SRTP policy (`lab_04_02_dtls_srtp_policy`)

```bash
make lab 04-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary?

## Standards

- **PRIMARY:** RFC 3711 SRTP; DTLS-SRTP fingerprint practice (structure)
- See also track [REFERENCES.md](../REFERENCES.md)
