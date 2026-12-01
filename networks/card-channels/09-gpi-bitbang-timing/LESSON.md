# 09 — GPI bit-bang timing

> **DEFENSIVE ONLY** — parse / validate / gate card-channel data. No cloning, relay, or SE key extraction.

## Mental model

Host façades model production SE channel formats with assertable failure modes.

## Diagram

```text
CS setup ≥ Tsu_cs before first edge
Data setup ≥ Tsu / hold ≥ Th
Teaching counters (ticks) — reject timing-violation
```

## Labs

- `09-01` — chip-select assert windows
- `09-02` — setup/hold teaching counters

```bash
./scripts/run-lab.sh 09-01
```

## Common Mistakes

Asserting CS after data edge; zero setup budget; ignoring hold.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile/partial input?
3. How does it connect to the next module?
4. Which production incident class does this prevent?

## Production depth

Named failure modes and assertable gates before ship.

## Standards

- **PRIMARY:** GPIO bit-bang CS/setup/hold teaching model
- See also track [REFERENCES.md](../REFERENCES.md)
