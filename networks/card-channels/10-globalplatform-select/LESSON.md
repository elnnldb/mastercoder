# 10 — GlobalPlatform SELECT

> **DEFENSIVE ONLY** — parse / validate / gate card-channel data. No cloning, relay, or SE key extraction.

## Mental model

Host façades model production SE channel formats with assertable failure modes.

## Diagram

```text
SELECT: CLA=00 INS=A4 P1=04 P2=00 Lc AID [Le]
Reject: empty AID, wrong CLA
FCI sketch: tag 6F ... (opaque teaching bytes)
```

## Labs

- `10-01` — GP SELECT AID encode/validate
- `10-02` — response FCI sketch parse

```bash
./scripts/run-lab.sh 10-01
```

## Common Mistakes

Empty AID; CLA with channel bits unvalidated; accepting non-6F FCI blindly.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile/partial input?
3. How does it connect to the next module?
4. Which production incident class does this prevent?

## Production depth

Named failure modes and assertable gates before ship.

## Standards

- **PRIMARY:** GlobalPlatform Card Specification SELECT / FCI
- See also track [REFERENCES.md](../REFERENCES.md)
