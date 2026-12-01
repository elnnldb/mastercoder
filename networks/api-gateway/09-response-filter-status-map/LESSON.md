# 09 — Response filter / status map

Host-testable gateway **core** (no Envoy/Kong/nginx). Product proxies are industry references only.

## Mental model

Response filter / status map.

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

- `09-01` — Status remap (`lab_09_01_status_remap`)
- `09-02` — Error envelope (`lab_09_02_error_envelope`)

```bash
make lab 09-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** RFC 9110 status codes; consistent API error envelopes
- See also track [REFERENCES.md](../REFERENCES.md)
