# 13 — XP golden packets

Host-testable media/bitstream sketches in C11 — no ffmpeg binary required for the core suite.

## Diagram

```text
  bitstream / boxes
       │
       ▼
  parse headers
       │
       ▼
  access units / frames
```

## Labs

- `13-01` — golden ADTS frame
- `13-02` — mutate NAL length reject

```bash
make lab ID=13-01
```

## Checkpoint

1. Can you explain the lab without scrolling?
2. What fails if length fields lie?

## Standards

- **PRIMARY:** Industry practice (golden vectors / characterization)
- See also track [REFERENCES.md](../REFERENCES.md)
