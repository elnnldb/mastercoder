# 14 — Observability access log

Host-testable gateway **core** (no Envoy/Kong/nginx). Product proxies are industry references only.

## Mental model

Observability access log.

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

- `14-01` — Access event (`lab_14_01_access_event`)
- `14-02` — Redact fields (`lab_14_02_redact_fields`)

```bash
make lab 14-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Structured logging practice; Envoy access-log concepts (industry)
- See also track [REFERENCES.md](../REFERENCES.md)
