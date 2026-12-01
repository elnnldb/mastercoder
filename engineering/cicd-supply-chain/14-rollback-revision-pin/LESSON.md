# 14 — Rollback revision pin

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable CI/CD & supply-chain policy sketches. No bypass of real signing infrastructure or production admission controllers.**

Fast rollback needs an immutable last-known-good revision pin.

## Mental model

revision pin → rollback

## Diagram

```text
  pin(service, digest)  ── LKG
        │
        ▼
   rollback(service) → restore pin.digest
```

## Labs

- `14-01` — Revision pin (`lab_14_01_revision_pin`)
- `14-02` — Rollback to pin (`lab_14_02_rollback_to_pin`)

```bash
make lab 14-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary?

## Standards

- **PRIMARY:** Immutable revision / rollback practice
- See also track [REFERENCES.md](../REFERENCES.md)
