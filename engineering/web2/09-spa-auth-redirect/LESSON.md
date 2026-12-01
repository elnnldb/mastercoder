# 09 — SPA auth redirect

## Mental model

Auth code redirect must validate state + allowlisted return URL.

## Diagram

```text
state match + redirect allow
```

## Labs

- `09-01` / `09-02` — filled LTHW references

```bash
./scripts/run-lab.sh 09-01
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

- **PRIMARY:** RFC 8252 / OAuth native+web practice
- See also track [REFERENCES.md](../REFERENCES.md)
