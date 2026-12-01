# 07 — PTS / DTS timeline

Host-testable media/bitstream sketches in C11 — no ffmpeg binary required for the core suite.

## Diagram

```text
  decode order (DTS):  I0  P3  B1  B2  P6  B4  B5
  display order (PTS): I0  B1  B2  P3  B4  B5  P6

  timebase rescale:  ts_out = ts_in * tb_out / tb_in
```

## Labs

- `07-01` — PTS vs DTS order
- `07-02` — timebase rescale

```bash
make lab ID=07-01
```

## Checkpoint

1. Can you explain the lab without scrolling?
2. What fails if length fields lie?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** ISO/IEC 14496-12 timing; FFmpeg timebase practice
- See also track [REFERENCES.md](../REFERENCES.md)
