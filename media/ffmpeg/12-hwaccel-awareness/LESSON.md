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

## Standards

- **PRIMARY:** FFmpeg HWAccel documentation (industry)
- See also track [REFERENCES.md](../REFERENCES.md)
