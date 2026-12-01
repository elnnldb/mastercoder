# 07 — Cache-Control headers

## Mental model

Parse max-age / no-store; private vs public.

## Diagram

```text
Cache-Control: max-age=…
```

## Labs

- `07-01` / `07-02` — filled LTHW references

```bash
./scripts/run-lab.sh 07-01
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

- **PRIMARY:** RFC 9111 HTTP Caching
- See also track [REFERENCES.md](../REFERENCES.md)
