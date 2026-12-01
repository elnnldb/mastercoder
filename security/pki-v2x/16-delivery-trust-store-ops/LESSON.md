# 16 — Delivery trust-store ops

**DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.**

## Mental model

Trust store version pin + emergency distrust gate.

## Diagram

```text
  Trust store version pin
       │
       ▼
  Emergency distrust gate
```

## Labs

- `16-01` — Trust store version pin (`lab_16_01_trust_store_version_pin`)
- `16-02` — Emergency distrust gate (`lab_16_02_emergency_distrust_gate`)

```bash
make lab 16-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / validate / fail-closed only)?

## Standards

- **PRIMARY:** NIST SP 800-57; industry trust-store ops
- See also track [REFERENCES.md](../REFERENCES.md)
