# 04 — DHT XOR distance

## Mental model

Kademlia routing uses XOR metric.

## Diagram

```text
XOR distance → k-bucket
```

## Labs

- `04-01` / `04-02` — filled LTHW references

```bash
./scripts/run-lab.sh 04-01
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

- **PRIMARY:** Kademlia (Maymounkov)
- See also track [REFERENCES.md](../REFERENCES.md)
