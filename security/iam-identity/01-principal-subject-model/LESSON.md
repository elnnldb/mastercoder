# 01 — Principal / subject model

**DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.**

## Mental model

Every access decision needs a typed principal: user, service, or device — not a free-form string.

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

- `01-01` — Principal kinds + ids (`lab_01_01_principal_kinds`)
- `01-02` — Subject binding check (`lab_01_02_subject_binding`)

```bash
make lab 01-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / gates / fail-closed only)?

## Standards

- **PRIMARY:** NIST SP 800-63; IAM industry practice — typed principals
- See also track [REFERENCES.md](../REFERENCES.md)
