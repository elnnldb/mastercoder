# 05 — T=1 block protocol

> **DEFENSIVE ONLY** — parse / validate / gate card-channel data. No cloning, relay, or SE key extraction.

## Mental model

Host façades model production SE channel formats with assertable failure modes.

## Diagram

```text
Block = NAD || PCB || LEN || INF[LEN] || LRC
PCB: I-block / R-block / S-block
LRC = XOR of all prior bytes (must be 0 incl. LRC)
```

## Labs

- `05-01` — parse I/R/S-block fields
- `05-02` — reject LRC fail

```bash
./scripts/run-lab.sh 05-01
```

## Common Mistakes

Skipping LRC; accepting LEN past buffer; confusing R-block with I-block.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile/partial input?
3. How does it connect to the next module?
4. Which production incident class does this prevent?

## Production depth

Named failure modes and assertable gates before ship.

## Standards

- **PRIMARY:** ISO/IEC 7816-3 T=1 block framing
- See also track [REFERENCES.md](../REFERENCES.md)
