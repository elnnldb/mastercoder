# 02 — Cookie jar policy

## Mental model

Set-Cookie attributes: Secure, HttpOnly, Path, Domain, SameSite.

## Diagram

```text
Set-Cookie → jar → request Cookie
```

## Labs

- `02-01` / `02-02` — filled LTHW references

```bash
./scripts/run-lab.sh 02-01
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

- **PRIMARY:** RFC 6265bis cookies
- See also track [REFERENCES.md](../REFERENCES.md)
