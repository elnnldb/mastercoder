# 02 — ISO 7816-4 APDU

> **DEFENSIVE ONLY** — parse / validate / gate card-channel data. No cloning, relay, or SE key extraction.

## Mental model

Host façades model production SE channel formats with assertable failure modes.

## Diagram

```text
Case1: CLA INS P1 P2
Case2: CLA INS P1 P2 Le
Case3: CLA INS P1 P2 Lc Data
Case4: CLA INS P1 P2 Lc Data Le
```

## Labs

- `02-01` — encode CAPDU cases 1–4
- `02-02` — decode + reject bad Lc

```bash
./scripts/run-lab.sh 02-01
```

## Common Mistakes

Lc/Data length mismatch; forgetting Le on case 4; treating extended Lc without gate.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile/partial input?
3. How does it connect to the next module?
4. Which production incident class does this prevent?

## Production depth

Named failure modes and assertable gates before ship.

## Standards

- **PRIMARY:** ISO/IEC 7816-4 command APDU cases
- See also track [REFERENCES.md](../REFERENCES.md)
