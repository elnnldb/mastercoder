# 00 — Card channel mindset

> **DEFENSIVE ONLY** — parse / validate / gate card-channel data. No cloning, relay, or SE key extraction.

## Mental model

Host façades model production SE channel formats with assertable failure modes.

## Diagram

```text
ISO 7816 contact ── APDU / T=0 / T=1
SWP (UICC↔CLF) ── ACT/CLT frames
SPI / UART / GPI ── host↔SE bit pipes
Ethics: PARSE+VALIDATE only — deny clone/relay/key-exfil
```

## Labs

- `00-01` — ISO vs SWP vs SPI vs UART vs GPI purposes
- `00-02` — ethics deny (clone / relay / key extract)

```bash
./scripts/run-lab.sh 00-01
```

## Common Mistakes

Treating SWP as SPI; using GPI for cloning; skipping ethics gates.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile/partial input?
3. How does it connect to the next module?
4. Which production incident class does this prevent?

## Production depth

Named failure modes and assertable gates before ship.

## Standards

- **PRIMARY:** ISO 7816 / ETSI SWP purpose map; ethics boundary
- See also track [REFERENCES.md](../REFERENCES.md)
