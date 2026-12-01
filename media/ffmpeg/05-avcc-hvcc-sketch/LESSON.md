# 05 — AVCC / HVCC sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable media/bitstream sketches in C11 — no ffmpeg binary required for the core suite.

## Diagram

```text
  sample entry
       │
       ▼
  AVCC / HVCC extradata
       ├── lengthSizeMinusOne
       └── NAL arrays (SPS / PPS / VPS…)
              │
              ▼
         length-prefixed NALs in mdat
```

## Labs

- `05-01` — AVCC extradata sketch
- `05-02` — HVCC NAL unit array

```bash
make lab ID=05-01
```

## Checkpoint

1. Can you explain the lab without scrolling?
2. What fails if length fields lie?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** ISO/IEC 14496-15 (AVC/HEVC in ISO BMFF) — AVCC/HVCC
- See also track [REFERENCES.md](../REFERENCES.md)
