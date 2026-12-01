# 17 — Delivery: access review

**DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.**

## Mental model

Periodic access review certifies entitlements; orphan principals (no owner / stale) fail the gate.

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

- `17-01` — Periodic review schedule (`lab_17_01_periodic_review`)
- `17-02` — Orphan principal gate (`lab_17_02_orphan_principal_gate`)

```bash
make lab 17-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / gates / fail-closed only)?

## Standards

- **PRIMARY:** Access certification / IGA industry — periodic review + orphan gate
- See also track [REFERENCES.md](../REFERENCES.md)
