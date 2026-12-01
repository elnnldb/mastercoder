# 08 — Bitstream filter mental model

Host-testable media/bitstream sketches in C11 — no ffmpeg binary required for the core suite.

## Diagram

```text
  producer ──► log / queue ──► consumers
                  │
                  ├── at-most / at-least / exactly-once sketch
                  └── retention / offset commit
```

## Labs

- `08-01` — BSF name map
- `08-02` — mp4toannexb sketch

```bash
make lab ID=08-01
```

## Checkpoint

1. Can you explain the lab without scrolling?
2. What fails if length fields lie?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** FFmpeg bitstream filters (industry docs)
- See also track [REFERENCES.md](../REFERENCES.md)
