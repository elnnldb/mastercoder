# 08 — RAG corpus ACL

**DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.**

Host-testable IP protection / compliance engineering in Rust (fixtures/mocks).
Outcome: doc ACL before retrieve.

## Mental model

RAG corpus ACL.

## Diagram

```text
  query + principal
         │
         ▼
  candidate docs
         │
         ▼
  ACL allow? (fail-closed)
         │
         ▼
  filtered retrieve set
```

## Labs

- `08-01` — Doc ACL model (`lab_08_01_doc_acl_model`)
- `08-02` — Retrieve filter by ACL (`lab_08_02_retrieve_acl_filter`)

```bash
make lab 08-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / compliance / fail-closed only — no piracy, DRM circumvention, or model-steal kits)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
