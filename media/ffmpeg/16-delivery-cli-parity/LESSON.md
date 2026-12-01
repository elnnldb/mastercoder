# 16 — Delivery: CLI / probe parity

Host-testable media/bitstream sketches in C11 — no ffmpeg binary required for the core suite.

## Diagram

```text
  probe summary struct
       │
       ▼
  CLI flag parity checklist
```

## Labs

- `16-01` — probe summary struct
- `16-02` — CLI flag parity checklist

```bash
make lab ID=16-01
```

## Checkpoint

1. Can you explain the lab without scrolling?
2. What fails if length fields lie?

## Standards

- **PRIMARY:** FFmpeg CLI / ffprobe parity (industry docs)
- See also track [REFERENCES.md](../REFERENCES.md)
