# 10 — MFA step-up policy

**DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.**

## Mental model

Sensitive actions declare required ACR/amr; session assurance must meet or exceed — else step up.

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

- `10-01` — ACR requirement table (`lab_10_01_acr_requirements`)
- `10-02` — amr step-up gate (`lab_10_02_amr_step_up`)

```bash
make lab 10-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / gates / fail-closed only)?

## Standards

- **PRIMARY:** NIST SP 800-63 AAL; OIDC ACR/amr — step-up per action
- See also track [REFERENCES.md](../REFERENCES.md)
