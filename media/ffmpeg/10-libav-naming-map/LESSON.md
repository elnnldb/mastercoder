# 10 — libav naming map

Host-testable media/bitstream sketches in C11 — no ffmpeg binary required for the core suite.

## Diagram

```text
  libav* naming map
       │
       ▼
  format vs codec roles
```

## Labs

- `10-01` — libav* naming map
- `10-02` — format vs codec roles

```bash
make lab ID=10-01
```

## Checkpoint

1. Can you explain the lab without scrolling?
2. What fails if length fields lie?

## Standards

- **PRIMARY:** FFmpeg libav* library map (industry docs)
- See also track [REFERENCES.md](../REFERENCES.md)
