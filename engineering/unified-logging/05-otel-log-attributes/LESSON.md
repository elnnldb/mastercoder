# 05 — OTel log attributes

Host-testable **unified format logging** (structured schemas, correlation, redaction, routing).
No SIEM vendor lock-in. Companion: `engineering/se-arch` (OTel), `engineering/llm-ai` (span redact), `security/controls`.

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

## Mental model

OTel-like log model: body + attributes; count drops explicitly.

Focus: body + attributes map; dropped attrs counted.

## Diagram

```text
  body + attrs[]
       |
       v
  apply attribute limit
       |
       +-- kept attrs
       +-- dropped_attributes_count += n
```

## Labs

- `05-01` — Body and attributes (`lab_05_01_body_and_attrs`)
- `05-02` — Dropped attrs count (`lab_05_02_dropped_attrs_count`)

```bash
make lab 05-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep fail-closed / no-silent-drop discipline?
3. Is every FIDELITY claim honest (sketch ≠ production SDK)?

## Standards

- **PRIMARY:** OpenTelemetry Logs Data Model (body, attributes, dropped count)
- See also track [REFERENCES.md](../REFERENCES.md)
