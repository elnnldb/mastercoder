# 05 — JWT authn gate sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable gateway **core** (no Envoy/Kong/nginx). Product proxies are industry references only.

## Mental model

JWT authn gate sketch.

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

- `05-01` — Bearer present (`lab_05_01_bearer_present`)
- `05-02` — Exp claim parse (`lab_05_02_exp_claim_parse`)

```bash
make lab 05-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** RFC 7519 JWT structure; OWASP API authn high-level — **no full crypto verify**
- See also track [REFERENCES.md](../REFERENCES.md)
