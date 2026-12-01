# 07 — Prompt caching confidentiality

**DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.**

Host-testable IP protection / compliance engineering in Rust (fixtures/mocks).
Outcome: tenant isolation of prompts.

## Mental model

Prompt caching confidentiality.

## Diagram

```text
  prompt + tenant_id
         │
         ▼
  cache key = tenant || hash
         │
         ▼
  lookup scoped to tenant
         │
         ▼
  HIT / MISS / DENY_CROSS
```

## Labs

- `07-01` — Tenant-keyed cache (`lab_07_01_tenant_keyed_cache`)
- `07-02` — Cross-tenant isolation deny (`lab_07_02_cross_tenant_deny`)

```bash
make lab 07-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / compliance / fail-closed only — no piracy, DRM circumvention, or model-steal kits)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
