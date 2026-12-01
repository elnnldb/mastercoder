# 04 — CSRF token gate

## Mental model

State-changing requests need matching CSRF token (double-submit / synchronizer).

## Diagram

```text
form token == session token
```

## Labs

- `04-01` / `04-02` — filled LTHW references

```bash
./scripts/run-lab.sh 04-01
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

- **PRIMARY:** OWASP CSRF Prevention
- See also track [REFERENCES.md](../REFERENCES.md)
