# 04 — Name constraints policy

**DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.**

## Mental model

Permitted and excluded DNS subtree sketches.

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

- `04-01` — Permitted subtree (`lab_04_01_permitted_subtree`)
- `04-02` — Excluded subtree (`lab_04_02_excluded_subtree`)

```bash
make lab 04-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / validate / fail-closed only)?

## Standards

- **PRIMARY:** RFC 5280 nameConstraints
- See also track [REFERENCES.md](../REFERENCES.md)
