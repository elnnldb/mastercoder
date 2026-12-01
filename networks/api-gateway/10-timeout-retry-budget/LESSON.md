# 10 — Timeout / retry budget

Host-testable gateway **core** (no Envoy/Kong/nginx). Product proxies are industry references only.

## Mental model

Timeout / retry budget.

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

- `10-01` — Deadline (`lab_10_01_deadline`)
- `10-02` — Retry budget (`lab_10_02_retry_budget`)

```bash
make lab 10-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Envoy timeout/retry concepts (industry) — deadline + budget
- See also track [REFERENCES.md](../REFERENCES.md)
