# 05 — JWT structure validate

**DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.**

## Mental model

JWTs are header.payload.signature; validate shape and alg allowlist before trusting claims. Optional HMAC sketch uses a test secret only.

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

- `05-01` — Parts + alg allowlist (`lab_05_01_parts_alg_allowlist`)
- `05-02` — Optional HMAC sketch (test secret) (`lab_05_02_hmac_sketch`)

```bash
make lab 05-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / gates / fail-closed only)?

## Standards

- **PRIMARY:** RFC 7519 JWT; RFC 7515 JWS (high-level) — structure + alg allowlist
- See also track [REFERENCES.md](../REFERENCES.md)
