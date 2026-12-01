# 02 — RBAC / ABAC policy

**DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.**

## Mental model

RBAC answers “does this role allow the action?”; ABAC adds attribute predicates (dept, clearance, resource tags).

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

- `02-01` — Role allow gate (`lab_02_01_role_allow`)
- `02-02` — Attribute predicate sketch (`lab_02_02_attribute_predicate`)

```bash
make lab 02-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / gates / fail-closed only)?

## Standards

- **PRIMARY:** NIST RBAC; ABAC industry (XACML concepts) — role allow + predicates
- See also track [REFERENCES.md](../REFERENCES.md)
