# 13 — Delivery Web2 gate

## Mental model

Ship only if cookie/CSRF/CORS/cache/upload gates green.

## Diagram

```text
checklist
```

## Labs

- `13-01` / `13-02` — filled LTHW references

```bash
./scripts/run-lab.sh 13-01
```

## Common Mistakes

Happy-path-only; unbounded input; treating façades as live mainnet/browser/CDN.

## Checkpoint

1. Core invariant?
2. Fail-closed path?
3. Link to next module?
4. Production gate?

## Production depth

Named failure modes, caps, and assert/golden gates before ship.

## Standards

- **PRIMARY:** Web delivery readiness
- See also track [REFERENCES.md](../REFERENCES.md)
