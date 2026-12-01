# 04 — OIDC ID-token claims

**DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.**

## Mental model

An ID token is only useful after iss, aud, exp, and sub pass fail-closed checks.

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

- `04-01` — iss + aud validate (`lab_04_01_iss_aud_validate`)
- `04-02` — exp + sub validate (`lab_04_02_exp_sub_validate`)

```bash
make lab 04-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / gates / fail-closed only)?

## Standards

- **PRIMARY:** OpenID Connect Core — ID Token iss/aud/exp/sub
- See also track [REFERENCES.md](../REFERENCES.md)
