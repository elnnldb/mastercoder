# 01 — FourCC & codec IDs

Host-testable media/bitstream sketches in C11 — no ffmpeg binary required for the core suite.

## Diagram

```text
  'H' '2' '6' '4'   ← FourCC chars (BE or LE packing)
        │
        ▼
  u32 fourcc ── lookup ──► codec_id / human name
```

## Labs

- `01-01` — pack/unpack FourCC
- `01-02` — codec id table lookup

```bash
make lab ID=01-01
```

## Checkpoint

1. Can you explain the lab without scrolling?
2. What fails if length fields lie?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** ISO BMFF FourCC practice; ITU-T H.264/H.265 codec naming
- See also track [REFERENCES.md](../REFERENCES.md)
