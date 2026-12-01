# 02 — Route priority / conflicts

Host-testable gateway **core** (no Envoy/Kong/nginx). Product proxies are industry references only.

## Mental model

Route priority / conflicts.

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

- `02-01` — Specificity score (`lab_02_01_specificity_score`)
- `02-02` — Conflict order (`lab_02_02_conflict_order`)

```bash
make lab 02-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Envoy-style route specificity (industry); exact beats prefix
- See also track [REFERENCES.md](../REFERENCES.md)
