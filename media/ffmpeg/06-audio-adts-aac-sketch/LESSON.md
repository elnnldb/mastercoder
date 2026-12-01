# 06 — ADTS AAC sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable media/bitstream sketches in C11 — no ffmpeg binary required for the core suite.

## Diagram

```text
  ADTS frame
  | sync 0xFFF | profile | freq | channels | frame_length | AAC payload |

  frame_length covers header + payload
       │
       ▼
  next ADTS sync…
```

## Labs

- `06-01` — ADTS header parse
- `06-02` — AAC frame length

```bash
make lab ID=06-01
```

## Checkpoint

1. Can you explain the lab without scrolling?
2. What fails if length fields lie?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** ISO/IEC 14496-3 AAC; ADTS framing industry practice
- See also track [REFERENCES.md](../REFERENCES.md)
