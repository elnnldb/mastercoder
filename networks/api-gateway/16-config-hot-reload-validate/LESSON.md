# 16 — Config hot-reload validate

Host-testable gateway **core** (no Envoy/Kong/nginx). Product proxies are industry references only.

## Mental model

Config hot-reload validate.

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

- `16-01` — Config validate (`lab_16_01_config_validate`)
- `16-02` — Atomic swap (`lab_16_02_atomic_swap`)

```bash
make lab 16-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Validate-before-swap ops practice for gateway config IR
- See also track [REFERENCES.md](../REFERENCES.md)
