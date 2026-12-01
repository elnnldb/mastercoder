# 03 — APDU status words

> **DEFENSIVE ONLY** — parse / validate / gate card-channel data. No cloning, relay, or SE key extraction.

## Mental model

Host façades model production SE channel formats with assertable failure modes.

## Diagram

```text
RAPDU = [Data...] || SW1 SW2
9000 = OK
61xx = more data (GET RESPONSE)
6A82 = file not found
6982 = security status not satisfied
```

## Labs

- `03-01` — SW1SW2 catalog
- `03-02` — map to Result / named failures

```bash
./scripts/run-lab.sh 03-01
```

## Common Mistakes

Treating 61xx as hard fail; ignoring 6xxx class; swallowing unknown SW.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile/partial input?
3. How does it connect to the next module?
4. Which production incident class does this prevent?

## Production depth

Named failure modes and assertable gates before ship.

## Standards

- **PRIMARY:** ISO/IEC 7816-4 status bytes
- See also track [REFERENCES.md](../REFERENCES.md)
