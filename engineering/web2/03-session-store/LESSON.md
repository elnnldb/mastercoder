# 03 — Session store

## Mental model

Server session id in cookie; store maps id → principal + expiry.

## Diagram

```text
sid → Session{user, exp}
```

## Labs

- `03-01` / `03-02` — filled LTHW references

```bash
./scripts/run-lab.sh 03-01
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

- **PRIMARY:** Web session practice
- See also track [REFERENCES.md](../REFERENCES.md)
