**No model theft, no scraped PII datasets, no biometric surveillance kits.**

# 00 — ML/CV mindset

## Mental model

Classical ML/CV on host CPU.

## Diagram

```text
dataset → metrics
```

## Labs

- `00-01` / `00-02` — filled LTHW references

```bash
./scripts/run-lab.sh 00-01
```

## Common Mistakes

Happy-path-only; unbounded inputs; treating façades as live systems.

## Checkpoint

1. Core invariant?
2. Fail-closed path?
3. Link to next module?
4. Production gate?

## Production depth

Named failure modes, caps, and assert/golden gates before ship.

## Standards

- **PRIMARY:** classical ML practice
- See also track [REFERENCES.md](../REFERENCES.md)
