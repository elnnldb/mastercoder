# 00 — Logging mindset

Host-testable **unified format logging** (structured schemas, correlation, redaction, routing).
No SIEM vendor lock-in. Companion: `engineering/se-arch` (OTel), `engineering/llm-ai` (span redact), `security/controls`.

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

## Mental model

Unstructured text is for humans; structured records are for machines and gates.

Focus: unstructured vs structured; fail-closed schema.

## Diagram

```text
  free-form string log
       |
       v
  structured record (schema)
       |
       +-- valid  -> emit
       +-- invalid -> REJECT (fail closed)
```

## Labs

- `00-01` — Unstructured vs structured (`lab_00_01_unstructured_vs_structured`)
- `00-02` — Fail-closed schema (`lab_00_02_fail_closed_schema`)

```bash
make lab 00-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep fail-closed / no-silent-drop discipline?
3. Is every FIDELITY claim honest (sketch ≠ production SDK)?

## Standards

- **PRIMARY:** Industry practice (structured logging); fail-closed schemas
- See also track [REFERENCES.md](../REFERENCES.md)
