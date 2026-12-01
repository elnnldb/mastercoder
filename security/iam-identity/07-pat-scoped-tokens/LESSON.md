# 07 — PAT scoped tokens

**DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.**

## Mental model

Personal access tokens carry scopes; resource access requires scope ∩ resource policy.

## Diagram

```text
  authorized scope
       │
       ▼
  discover → test → evidence
       │
       ▼
  finding (severity / CVSS sketch) → retest
```

## Labs

- `07-01` — Scope set model (`lab_07_01_scope_set`)
- `07-02` — Scope ∩ resource gate (`lab_07_02_scope_resource_gate`)

```bash
make lab 07-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / gates / fail-closed only)?

## Standards

- **PRIMARY:** OAuth scopes (RFC 6749); industry PAT practice
- See also track [REFERENCES.md](../REFERENCES.md)
