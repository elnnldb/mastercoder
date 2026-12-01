# 05 — CORS preflight

## Mental model

Cross-origin XHR needs ACAO/ACAH allowlists; preflight OPTIONS.

## Diagram

```text
Origin allowlist → ACAO
```

## Labs

- `05-01` / `05-02` — filled LTHW references

```bash
./scripts/run-lab.sh 05-01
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

- **PRIMARY:** Fetch CORS; WHATWG
- See also track [REFERENCES.md](../REFERENCES.md)
