# 08 — NACK/RTX sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

**DEFENSIVE / INTEROP ONLY — host-testable WebRTC protocol sketches. No crypto forge, call interception abuse, or unauthorized media capture.**

Sequence gaps produce NACK lists requesting RTX retransmission.

## Mental model

seq gap → nack

## Diagram

```text
  received seqs
        │
        ▼
   detect gaps → missing[]
        │ empty → no NACK
        ▼
   NACK { seqs } → RTX
```

## Labs

- `08-01` — Seq gap detect (`lab_08_01_seq_gap`)
- `08-02` — NACK list (`lab_08_02_nack_list`)

```bash
make lab 08-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary?

## Standards

- **PRIMARY:** RTP NACK / RTX industry practice (RFC 4585 concepts)
- See also track [REFERENCES.md](../REFERENCES.md)
