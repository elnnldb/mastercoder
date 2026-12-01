# 00 — PKI mindset

**DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.**

## Mental model

Trust anchors pin what you believe; validation fails closed on unknown.

## Diagram

```text
  root CA
       │
       ▼
  intermediate
       │
       ▼
  end-entity cert
       │
       ▼
  verifier trust anchor
```

## Labs

- `00-01` — Trust anchor pin (`lab_00_01_trust_anchor`)
- `00-02` — Fail-closed validate (`lab_00_02_fail_closed_validate`)

```bash
make lab 00-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / validate / fail-closed only)?

## Standards

- **PRIMARY:** RFC 5280; NIST SP 800-57 — trust anchors & fail-closed
- See also track [REFERENCES.md](../REFERENCES.md)
