# 07 — SPI SE framing

> **DEFENSIVE ONLY** — parse / validate / gate card-channel data. No cloning, relay, or SE key extraction.

## Mental model

Host façades model production SE channel formats with assertable failure modes.

## Diagram

```text
CS↓ ── opcode ── len ── payload ── [CRC/LRC] ── CS↑
Buffer capacity must >= claimed len (reject overrun)
```

## Labs

- `07-01` — SPI SE transaction sketch
- `07-02` — reject overrun / bad CRC

```bash
./scripts/run-lab.sh 07-01
```

## Common Mistakes

Ignoring CS order; trusting len past RX buffer; optional CRC not checked when present.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile/partial input?
3. How does it connect to the next module?
4. Which production incident class does this prevent?

## Production depth

Named failure modes and assertable gates before ship.

## Standards

- **PRIMARY:** Host↔SE SPI transaction framing (vendor-agnostic sketch)
- See also track [REFERENCES.md](../REFERENCES.md)
