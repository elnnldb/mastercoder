# 03 — Code snippet origin scan

**DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.**

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable IP protection / compliance engineering in Rust (fixtures/mocks).
Outcome: hash/ngram overlap sketch vs corpus — synthetic.

## Mental model

Code snippet origin scan.

## Diagram

```text
  candidate snippet
         │
         ▼
  hash / n-gram features
         │
         ▼
  compare synthetic corpus
         │
         ▼
  overlap score → gate
```

## Labs

- `03-01` — Hash overlap vs corpus (`lab_03_01_hash_overlap_scan`)
- `03-02` — N-gram overlap sketch (`lab_03_02_ngram_overlap_sketch`)

```bash
make lab 03-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / compliance / fail-closed only — no piracy, DRM circumvention, or model-steal kits)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
