# 13 — KYC document check sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

**DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.**

## Mental model

Document checks are typed results: doc type + expiry + face-match *result enum* — never biometrics attack content.

## Diagram

```text
  collected → under_review → verified | rejected
```

## Labs

- `13-01` — Doc type + expiry gate (`lab_13_01_doc_type_expiry`)
- `13-02` — Face-match result enum (`lab_13_02_face_match_result`)

```bash
make lab 13-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / gates / fail-closed only)?

## Standards

- **PRIMARY:** KYC / identity-proofing industry high-level — result enums only
- See also track [REFERENCES.md](../REFERENCES.md)
