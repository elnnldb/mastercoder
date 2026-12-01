# 15 — Plugin chain order

Host-testable gateway **core** (no Envoy/Kong/nginx). Product proxies are industry references only.

Gateways compose auth, rate-limit, transform, and upstream as an ordered filter pipeline. Wrong order is a real outage class: rate-limiting before auth burns quota on anonymous abuse, or a rewrite before ACL lets traffic slip past the rule you thought you wrote.

## Mental model

Plugin chain order.

## Diagram

```text
  client request
       │
       ▼
  ┌────────────┐
  │ 1. auth    │  identify / reject first
  └─────┬──────┘
        ▼
  ┌────────────┐
  │ 2. ACL     │  authorize the principal
  └─────┬──────┘
        ▼
  ┌────────────┐
  │ 3. rate    │  quota only authenticated traffic
  └─────┬──────┘
        ▼
  ┌────────────┐
  │ 4. rewrite │  mutate path/headers last
  └─────┬──────┘
        ▼
     upstream
```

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
