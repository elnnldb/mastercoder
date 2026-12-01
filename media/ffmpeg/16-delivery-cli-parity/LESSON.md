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

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** FFmpeg CLI / ffprobe parity (industry docs)
- See also track [REFERENCES.md](../REFERENCES.md)
