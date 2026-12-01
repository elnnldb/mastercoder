# 01 — ISO 7816 ATR sketch

> **DEFENSIVE ONLY** — parse / validate / gate card-channel data. No cloning, relay, or SE key extraction.

## Mental model

Host façades model production SE channel formats with assertable failure modes.

## Diagram

```text
TS || T0 || TA1..TD1 || ... || historical || TCK?
     |    |
     |    +-- Y (TA/TB/TC/TD present) + K (# historical)
     +-- initial character (3B / 3F)
```

## Labs

- `01-01` — parse TS / T0 / TD chain / historical as data
- `01-02` — reject truncated ATR / bad TS

```bash
./scripts/run-lab.sh 01-01
```

## Common Mistakes

Assuming fixed-length ATR; ignoring TD presence bits; accepting truncated dumps.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile/partial input?
3. How does it connect to the next module?
4. Which production incident class does this prevent?

## Production depth

Named failure modes and assertable gates before ship.

## Standards

- **PRIMARY:** ISO/IEC 7816-3 ATR structure
- See also track [REFERENCES.md](../REFERENCES.md)
