# 13 — BDD delivery gate

## Mental model

Ship when registry, docs, and anti-flake gates green.

## Diagram

```text
bdd flags → ship
```

## Labs

- `13-01` / `13-02` — filled LTHW references

```bash
./scripts/run-lab.sh 13-01
```

## Common Mistakes

Happy-path stubs; unbounded inputs; treating façades as live systems.

## Checkpoint

1. Core invariant?
2. Fail-closed path?
3. Link to next module?
4. Production gate?

## Production depth

Named failure modes, caps, and assert/golden gates before ship.

## Standards

- **PRIMARY:** BDD pipeline readiness
- See also track [REFERENCES.md](../REFERENCES.md)
