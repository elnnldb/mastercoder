# 12 — KYC verification states

**DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.**

## Mental model

KYC is a state machine: collect → review → verified/rejected, with PII minimization flags on stored fields.

## Diagram

```text
  collected → under_review → verified | rejected
                 │
                 └── resubmit ──► under_review
```

## Labs

- `12-01` — Collect → review → verdict SM (`lab_12_01_kyc_state_machine`)
- `12-02` — PII minimization flags (`lab_12_02_pii_minimization`)

```bash
make lab 12-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / gates / fail-closed only)?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** NIST SP 800-63 IAL; eIDAS / KYC industry high-level
- See also track [REFERENCES.md](../REFERENCES.md)
