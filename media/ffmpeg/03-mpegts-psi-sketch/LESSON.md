# 03 — MPEG-TS PSI sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable media/bitstream sketches in C11 — no ffmpeg binary required for the core suite.

## Diagram

```text
  TS packet (188 B)  sync=0x47
       │
       ├── PID ──► PAT ──► program map PIDs
       │                      │
       │                      ▼
       └── PID ──► PMT ──► elementary stream PIDs
```

## Labs

- `03-01` — TS sync + PID
- `03-02` — PAT/PMT sketch

```bash
make lab ID=03-01
```

## Checkpoint

1. Can you explain the lab without scrolling?
2. What fails if length fields lie?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** ISO/IEC 13818-1 (MPEG-TS) PSI sketch
- See also track [REFERENCES.md](../REFERENCES.md)
