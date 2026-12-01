# 15 — Plugin chain order

Host-testable gateway **core** (no Envoy/Kong/nginx). Product proxies are industry references only.

## Mental model

Plugin chain order.

## Labs

- `15-01` — Pipeline order (`lab_15_01_pipeline_order`)
- `15-02` — Order invariants (`lab_15_02_order_invariants`)

```bash
make lab 15-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Kong/Envoy filter-chain order (industry) — auth before rate-limit invariants
- See also track [REFERENCES.md](../REFERENCES.md)
