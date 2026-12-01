# 01 — Route match path + method

Host-testable gateway **core** (no Envoy/Kong/nginx). Product proxies are industry references only.

## Mental model

Route match path + method.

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

- `01-01` — Path prefix/exact (`lab_01_01_path_prefix_exact`)
- `01-02` — Method match (`lab_01_02_method_match`)

```bash
make lab 01-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** RFC 9110 HTTP Semantics (request target, methods)
- See also track [REFERENCES.md](../REFERENCES.md)
