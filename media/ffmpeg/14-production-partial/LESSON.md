# 14 — Production partial parse

Host-testable media/bitstream sketches in C11 — no ffmpeg binary required for the core suite.

## Diagram

```text
  kernel / peer ── signal ──► process
                                 │
                    blocked? ──yes──► pending queue
                       │ no
                       ▼
                    handler / default / ignore
```

## Labs

- `14-01` — partial TS assemble
- `14-02` — need-more-data signal

```bash
make lab ID=14-01
```

## Checkpoint

1. Can you explain the lab without scrolling?
2. What fails if length fields lie?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** Industry defensive parsing (need-more / partial)
- See also track [REFERENCES.md](../REFERENCES.md)
