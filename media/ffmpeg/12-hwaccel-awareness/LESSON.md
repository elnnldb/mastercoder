# 12 — HWAccel awareness

Host-testable media/bitstream sketches in C11 — no ffmpeg binary required for the core suite.

## Diagram

```text
  hwaccel name catalog
       │
       ▼
  hw frames ctx sketch
```

## Labs

- `12-01` — hwaccel name catalog
- `12-02` — hw frames ctx sketch

```bash
make lab ID=12-01
```

## Checkpoint

1. Can you explain the lab without scrolling?
2. What fails if length fields lie?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** FFmpeg HWAccel documentation (industry)
- See also track [REFERENCES.md](../REFERENCES.md)
