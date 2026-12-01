# 00 — IAM mindset

**DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.**

## Mental model

Identity names who; authentication proves who; authorization decides what. Least privilege + fail-closed.

## Diagram

```text
  identity proof
       │
       ▼
  token / session
       │
       ▼
  policy decision
       │
       ▼
  resource access
```

## Labs

- `00-01` — Identity vs authn vs authz (`lab_00_01_identity_authn_authz`)
- `00-02` — Least privilege + fail-closed (`lab_00_02_least_privilege_fail_closed`)

```bash
make lab 00-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / gates / fail-closed only)?

## Standards

- **PRIMARY:** NIST SP 800-63; least-privilege practice — identity vs authn vs authz; fail-closed
- See also track [REFERENCES.md](../REFERENCES.md)
