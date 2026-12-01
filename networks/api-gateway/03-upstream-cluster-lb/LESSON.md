# 03 — Upstream cluster load balancing

Host-testable gateway **core** (no Envoy/Kong/nginx). Product proxies are industry references only.

## Mental model

Upstream cluster load balancing.

## Diagram

```text
  request (method + path + headers)
       │
       ▼
  route table (priority / specificity)
       │
       ▼
  plugin chain → upstream
```

## Labs

- `03-01` — Round-robin (`lab_03_01_round_robin`)
- `03-02` — Weighted pick (`lab_03_02_weighted_pick`)

```bash
make lab 03-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Envoy cluster LB concepts (industry) — RR / weighted
- See also track [REFERENCES.md](../REFERENCES.md)
