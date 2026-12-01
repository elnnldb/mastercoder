# 04 — Access policy ACL

**DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.**

## Mental model

Identity → path capability; deny by default.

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

- `04-01` — Identity → path capability (`lab_04_01_identity_path_cap`)
- `04-02` — Deny-by-default ACL check (`lab_04_02_deny_by_default`)

```bash
make lab 04-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / correct-use only)?

## Standards

- **PRIMARY:** Vault ACL / IAM policy concepts
- See also track [REFERENCES.md](../REFERENCES.md)
