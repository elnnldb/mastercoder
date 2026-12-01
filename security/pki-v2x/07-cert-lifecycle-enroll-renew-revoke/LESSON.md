# 07 — Cert lifecycle

**DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.**

## Mental model

State machine: enroll → active → renew → revoke.

## Diagram

```text
  enroll → issued → renew? → revoke / expire
              │                  │
              └── OCSP/CRL status ──► verifiers
```

## Labs

- `07-01` — Lifecycle states (`lab_07_01_lifecycle_states`)
- `07-02` — Transition gates (`lab_07_02_transition_gates`)

```bash
make lab 07-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / validate / fail-closed only)?

## Standards

- **PRIMARY:** NIST SP 800-57; industry CA lifecycle
- See also track [REFERENCES.md](../REFERENCES.md)
