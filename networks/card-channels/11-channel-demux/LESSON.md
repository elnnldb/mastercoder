# 11 — Logical channel demux

> **DEFENSIVE ONLY** — parse / validate / gate card-channel data. No cloning, relay, or SE key extraction.

## Mental model

Host façades model production SE channel formats with assertable failure modes.

## Diagram

```text
CLA low bits: channel 0..3 (basic)
Extended CLA may carry higher channels — teaching max=19
Reject channel out of range
```

## Labs

- `11-01` — demux channel id from CLA
- `11-02` — reject channel OOR / demux table

```bash
./scripts/run-lab.sh 11-01
```

## Common Mistakes

Ignoring CLA channel bits; allowing channel 20+; confusing secure messaging bits.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile/partial input?
3. How does it connect to the next module?
4. Which production incident class does this prevent?

## Production depth

Named failure modes and assertable gates before ship.

## Standards

- **PRIMARY:** ISO/IEC 7816-4 logical channels
- See also track [REFERENCES.md](../REFERENCES.md)
