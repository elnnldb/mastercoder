**Authorized lab chaos only — no production attacks / unauthorized outages.**

# 00 — Chaos & load mindset

## Mental model

Load + controlled faults prove SLOs; blast radius stays capped.

## Diagram

```text
load gens → SUT → metrics; fault injectors on deps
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

- **PRIMARY:** Google SRE / principles of chaos engineering
- See also track [REFERENCES.md](../REFERENCES.md)
