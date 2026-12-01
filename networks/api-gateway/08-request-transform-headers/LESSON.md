# 08 — Request transform headers

Host-testable gateway **core** (no Envoy/Kong/nginx). Product proxies are industry references only.

## Mental model

Request transform headers.

## Diagram

```text
  inbound request
       │
       ▼
  header / path rewrite plugins
       │  add / drop / rename
       ▼
  upstream request
```

## Labs

- `08-01` — Add/strip headers (`lab_08_01_add_strip`)
- `08-02` — Rename headers (`lab_08_02_rename_headers`)

```bash
make lab 08-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** RFC 9110 header fields — add/strip/rename at the edge
- See also track [REFERENCES.md](../REFERENCES.md)
