# 17 — Canary traffic split

Host-testable gateway **core** (no Envoy/Kong/nginx). Product proxies are industry references only.

## Mental model

Canary traffic split.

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

- `17-01` — Weight split (`lab_17_01_weight_split`)
- `17-02` — Canary pick (`lab_17_02_canary_pick`)

```bash
make lab 17-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Progressive delivery / canary weight split (industry)
- See also track [REFERENCES.md](../REFERENCES.md)
