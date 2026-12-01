# 04 — Health checks / outlier

Host-testable gateway **core** (no Envoy/Kong/nginx). Product proxies are industry references only.

## Mental model

Health checks / outlier.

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

- `04-01` — Healthy set (`lab_04_01_healthy_set`)
- `04-02` — Outlier eject (`lab_04_02_outlier_eject`)

```bash
make lab 04-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Envoy health checking / outlier detection concepts (industry)
- See also track [REFERENCES.md](../REFERENCES.md)
