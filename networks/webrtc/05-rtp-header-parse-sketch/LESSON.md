# 05 — RTP header parse sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

**DEFENSIVE / INTEROP ONLY — host-testable WebRTC protocol sketches. No crypto forge, call interception abuse, or unauthorized media capture.**

RTP headers expose PT, sequence, timestamp, and SSRC for media path debugging.

## Mental model

PT/seq/ts/ssrc

## Diagram

```text
  RTP packet
        │
        ▼
  header: PT | seq | timestamp | SSRC
        │
        ▼
  payload…
```

## Labs

- `05-01` — PT/seq (`lab_05_01_rtp_pt_seq`)
- `05-02` — timestamp/SSRC (`lab_05_02_rtp_ts_ssrc`)

```bash
make lab 05-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary?

## Standards

- **PRIMARY:** RFC 3550 RTP
- See also track [REFERENCES.md](../REFERENCES.md)
