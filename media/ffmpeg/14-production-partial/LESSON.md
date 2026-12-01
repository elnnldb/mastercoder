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

## Standards

- **PRIMARY:** Industry defensive parsing (need-more / partial)
- See also track [REFERENCES.md](../REFERENCES.md)
