> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production stacks.

# 16 — SPIFFE SVID / mesh identity sketch

## Mental model

SPIFFE IDs name workloads; SVIDs are short-lived certs. Mesh sidecars authenticate by SPIFFE ID, not IP. Host policy IR only.

## Diagram

```text
  SPIFFE ID: spiffe://trust.domain/ns/sa
       │
       ▼ SVID (x509 sketch fields)
  sidecar mTLS ── peer ID allowlist ──► accept/deny
```

## Labs

- `16-01` / `16-02` — filled references

```bash
./scripts/run-lab.sh 16-01
```

## Common Mistakes

Happy-path-only; unbounded input; treating façade as live cluster/product.

## Checkpoint

1. Core invariant?
2. Fail-closed behavior?
3. Adjacent module link?
4. Why FIDELITY?

## Production depth

Named failure modes, caps, and golden/assert gates before ship.

## Standards

- **PRIMARY:** SPIFFE / SPIRE documentation; x509-SVID
- See also track [REFERENCES.md](../REFERENCES.md)
