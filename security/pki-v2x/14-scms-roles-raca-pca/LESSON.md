# 14 — SCMS roles

**DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.**

SCMS separates enrollment, authorization, and privacy so vehicles get short-lived credentials without a single CA minting everything. Collapsing RA/CA/PCA/LA into one role breaks unlinkability and audit boundaries—the failure mode real deployments design against.

## Mental model

SCMS role map: RA / CA / PCA / LA as catalog.

## Diagram

```text
  Vehicle / EE
       │
       │ enrollment request
       ▼
  ┌─────────┐     approve / forward      ┌─────────┐
  │   RA    │───────────────────────────►│   CA    │  (enrollment CA)
  └─────────┘                            └────┬────┘
                                              │ enrollment cert
                                              ▼
                                         ┌─────────┐
                                         │   PCA   │  issues pseudonym
                                         └────┬────┘  cert batches
                                              │
                                              ▼
                                           Vehicle
                                              │
                                    misbehavior report
                                              ▼
                                         ┌─────────┐
                                         │   LA    │  linkage / revoke
                                         └─────────┘
```

## Labs

- `14-01` — SCMS role map (`lab_14_01_scms_role_map`)
- `14-02` — Role capability gate (`lab_14_02_role_capability_gate`)

```bash
make lab 14-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / validate / fail-closed only)?

## Standards

- **PRIMARY:** CAMP/SCMS roles (industry)
- See also track [REFERENCES.md](../REFERENCES.md)
