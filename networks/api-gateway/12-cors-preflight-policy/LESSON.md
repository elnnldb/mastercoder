# 12 — CORS preflight policy

Host-testable gateway **core** (no Envoy/Kong/nginx). Product proxies are industry references only.

## Mental model

CORS preflight policy.

## Diagram

```text
  Principal / Subject
       │  credentials / assertion
       ▼
  Identity provider ──► token / session
       │
       ▼
  Policy engine (RBAC / ABAC)
       │ allow / deny
       ▼
  Resource
```

## Labs

- `12-01` — Allow origin (`lab_12_01_allow_origin`)
- `12-02` — Preflight headers (`lab_12_02_preflight_headers`)

```bash
make lab 12-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Fetch CORS (WHATWG); RFC 9110 OPTIONS
- See also track [REFERENCES.md](../REFERENCES.md)
