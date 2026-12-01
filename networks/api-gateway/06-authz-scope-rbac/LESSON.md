# 06 — Authz scope / RBAC

Host-testable gateway **core** (no Envoy/Kong/nginx). Product proxies are industry references only.

## Mental model

Authz scope / RBAC.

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

- `06-01` — Scope allow (`lab_06_01_scope_allow`)
- `06-02` — Role RBAC (`lab_06_02_role_rbac`)

```bash
make lab 06-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** OAuth scope high-level; OWASP API5 broken function-level authz map
- See also track [REFERENCES.md](../REFERENCES.md)
