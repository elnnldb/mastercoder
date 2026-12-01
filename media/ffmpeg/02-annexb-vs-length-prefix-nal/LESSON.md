# 02 — Annex-B vs length-prefix NAL

Host-testable media/bitstream sketches in C11 — no ffmpeg binary required for the core suite.

## Diagram

```text
  Annex-B:  ... 00 00 01 | NAL | 00 00 01 | NAL ...
  AVCC:     | len(N) | NAL-bytes | len(M) | NAL-bytes ...

  start-code framing          length-prefix framing
         │                            │
         └──────── demuxer chooses ───┘
```

## Labs

- `02-01` — Annex-B start codes
- `02-02` — AVCC-style length prefix

```bash
make lab ID=02-01
```

## Checkpoint

1. Can you explain the lab without scrolling?
2. What fails if length fields lie?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** ITU-T H.264 / H.265 NAL unit framing (Annex B vs length-prefix)
- See also track [REFERENCES.md](../REFERENCES.md)
