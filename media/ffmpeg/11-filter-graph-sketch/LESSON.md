# 11 — Filter graph sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable media/bitstream sketches in C11 — no ffmpeg binary required for the core suite.

## Diagram

```text
  tokenize + tools
       │
       ▼
  model step
       │
       ▼
  parse / act / respond
```

## Labs

- `11-01` — filter chain tokens
- `11-02` — scale/pad sketch

```bash
make lab ID=11-01
```

## Checkpoint

1. Can you explain the lab without scrolling?
2. What fails if length fields lie?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** FFmpeg libavfilter graph (industry docs)
- See also track [REFERENCES.md](../REFERENCES.md)
