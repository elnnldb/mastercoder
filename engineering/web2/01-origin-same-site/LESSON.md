# 01 — Origin & SameSite

## Mental model

Origin = scheme+host+port. SameSite cookies limit CSRF surface.

## Diagram

```text
https://a.com ≠ https://b.com
```

## Labs

- `01-01` / `01-02` — filled LTHW references

```bash
./scripts/run-lab.sh 01-01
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

- **PRIMARY:** RFC 6454 Origin; Cookies SameSite
- See also track [REFERENCES.md](../REFERENCES.md)
