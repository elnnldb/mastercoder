# 13 — API versioning strip / rewrite

Host-testable gateway **core** (no Envoy/Kong/nginx). Product proxies are industry references only.

## Mental model

API versioning strip / rewrite.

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

- `13-01` — Path version (`lab_13_01_path_version`)
- `13-02` — Header version rewrite (`lab_13_02_header_version_rewrite`)

```bash
make lab 13-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** OpenAPI 3.x as contract edge; path/header versioning practice
- See also track [REFERENCES.md](../REFERENCES.md)
