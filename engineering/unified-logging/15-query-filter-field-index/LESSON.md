# 15 — Query filter field index

Host-testable **unified format logging** (structured schemas, correlation, redaction, routing).
No SIEM vendor lock-in. Companion: `engineering/se-arch` (OTel), `engineering/llm-ai` (span redact), `security/controls`.

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

## Mental model

Index which records have which fields for fast filters.

Focus: field presence index for filter.

## Diagram

```text
  records[]
       │
       ▼
  build presence index: field → [ids]
       │
       ▼
  filter(field present) → matching ids
```

## Labs

- `15-01` — Presence index (`lab_15_01_presence_index`)
- `15-02` — Filter by field (`lab_15_02_filter_by_field`)

```bash
make lab 15-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep fail-closed / no-silent-drop discipline?
3. Is every FIDELITY claim honest (sketch ≠ production SDK)?

## Standards

- **PRIMARY:** Search/index concepts (field presence); not a SIEM product
- See also track [REFERENCES.md](../REFERENCES.md)
