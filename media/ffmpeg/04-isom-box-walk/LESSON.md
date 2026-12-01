# 04 — ISO BMFF box walk

Host-testable media/bitstream sketches in C11 — no ffmpeg binary required for the core suite.

## Diagram

```text
  [ftyp][moov][mdat]...
     │     │
     │     ├── [trak][trak]...
     │     └── [mvhd]
     └── brand / compatible brands

  box = | size | type | payload... |
```

## Labs

- `04-01` — ISO BMFF box header
- `04-02` — ftyp brand walk

```bash
make lab ID=04-01
```

## Checkpoint

1. Can you explain the lab without scrolling?
2. What fails if length fields lie?

## Standards

- **PRIMARY:** ISO/IEC 14496-12 (ISO BMFF)
- See also track [REFERENCES.md](../REFERENCES.md)
