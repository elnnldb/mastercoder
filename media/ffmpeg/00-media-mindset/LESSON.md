# 00 — Media mindset

Host-testable media/bitstream sketches in C11 — no ffmpeg binary required for the core suite.

## Diagram

```text
  container file
       │  demux
       ▼
  packets (codec bitstream)
       │  decode
       ▼
  frames / samples ──► filter / encode / mux ──► output
```

## Labs

- `00-01` — demux vs decode roles
- `00-02` — container↔codec map

```bash
make lab ID=00-01
```

## Checkpoint

1. Can you explain the lab without scrolling?
2. What fails if length fields lie?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** Industry practice (FFmpeg docs: demux/decode pipeline)
- See also track [REFERENCES.md](../REFERENCES.md)
