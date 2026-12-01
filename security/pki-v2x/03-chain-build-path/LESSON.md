# 03 — Chain build path

**DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.**

Path building walks leaf → intermediate(s) → trust anchor and enforces constraints like `pathLenConstraint`. Accepting a leaf without a complete chain, or allowing unbounded intermediates, is how forged or mis-issued certificates slip past “signature looked fine” checks.

## Mental model

Build leaf→intermediate→root; enforce max path length.

## Diagram

```text
  leaf cert
     │ signed by
     ▼
  intermediate CA  (depth 1)
     │ signed by
     ▼
  intermediate CA  (depth 2)   ◄── reject if depth > max_path_len
     │ signed by
     ▼
  trust anchor / root

  validate each link: signature, validity, name constraints, KU/EKU
  fail-closed if any link missing or over length
```

## Labs

- `03-01` — Leaf→inter→root (`lab_03_01_leaf_inter_root`)
- `03-02` — Max path length (`lab_03_02_max_path_length`)

```bash
make lab 03-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / validate / fail-closed only)?

## Standards

- **PRIMARY:** RFC 5280 certification path validation / pathLenConstraint
- See also track [REFERENCES.md](../REFERENCES.md)
