> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production stacks.

# 18 — Service mesh sidecar sketch

## Mental model

Sidecars intercept east-west traffic: listen port → upstream cluster → retry/timeout policy. Sketch the proxy route table — not Envoy.

## Diagram

```text
  app :8080
    │ iptables/redirect
    ▼
  sidecar inbound ── authz ──► outbound cluster
                     retries/timeouts
```

## Labs

- `18-01` / `18-02` — filled references

```bash
./scripts/run-lab.sh 18-01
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

- **PRIMARY:** Service mesh data-plane concepts (Envoy/Istio vocabulary as industry refs)
- See also track [REFERENCES.md](../REFERENCES.md)
