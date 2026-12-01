# 15 — Federation SAML / OIDC map

**DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.**

## Mental model

Map SAML NameID to OIDC sub; restrict audience so foreign assertions cannot wander.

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

- `15-01` — NameID → sub mapping (`lab_15_01_nameid_sub_map`)
- `15-02` — Audience restrict (`lab_15_02_audience_restrict`)

```bash
make lab 15-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / gates / fail-closed only)?

## Standards

- **PRIMARY:** SAML 2.0 (OASIS); OpenID Connect Core — NameID/sub + audience
- See also track [REFERENCES.md](../REFERENCES.md)
