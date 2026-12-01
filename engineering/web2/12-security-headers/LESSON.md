# 12 — Security headers

## Mental model

CSP/frame-ancestors/HSTS presence checklist.

## Diagram

```text
header gates
```

## Labs

- `12-01` / `12-02` — filled LTHW references

```bash
./scripts/run-lab.sh 12-01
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

- **PRIMARY:** OWASP Secure Headers
- See also track [REFERENCES.md](../REFERENCES.md)
