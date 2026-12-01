# 08 — UART SE framing

> **DEFENSIVE ONLY** — parse / validate / gate card-channel data. No cloning, relay, or SE key extraction.

## Mental model

Host façades model production SE channel formats with assertable failure modes.

## Diagram

```text
ATPDU = LEN(u16 BE) || APDU-bytes
UART gates: framing_error / parity_error / baud_mismatch → fail closed
```

## Labs

- `08-01` — length-prefixed APDU over serial
- `08-02` — baud/framing error flags as gates

```bash
./scripts/run-lab.sh 08-01
```

## Common Mistakes

Ignoring framing_error; LEN endian mistakes; accepting partial frames.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile/partial input?
3. How does it connect to the next module?
4. Which production incident class does this prevent?

## Production depth

Named failure modes and assertable gates before ship.

## Standards

- **PRIMARY:** UART ATPDU length-prefix façade
- See also track [REFERENCES.md](../REFERENCES.md)
