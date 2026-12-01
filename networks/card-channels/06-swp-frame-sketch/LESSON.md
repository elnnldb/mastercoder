# 06 — SWP frame sketch

> **DEFENSIVE ONLY** — parse / validate / gate card-channel data. No cloning, relay, or SE key extraction.

## Mental model

Host façades model production SE channel formats with assertable failure modes.

## Diagram

```text
ETSI TS 102 613 concepts (data only):
ACT: activation / power / control framing
CLT: contactless payload tunnel
Header: type || flags || length || payload...
```

## Labs

- `06-01` — ACT/CLT header field parse
- `06-02` — reject bad length

```bash
./scripts/run-lab.sh 06-01
```

## Common Mistakes

Confusing ACT with CLT; accepting length past buffer; no max clamp.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile/partial input?
3. How does it connect to the next module?
4. Which production incident class does this prevent?

## Production depth

Named failure modes and assertable gates before ship.

## Standards

- **PRIMARY:** ETSI TS 102 613 SWP framing concepts
- See also track [REFERENCES.md](../REFERENCES.md)
