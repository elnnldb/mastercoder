# 04 — ECS-like field set

Host-testable **unified format logging** (structured schemas, correlation, redaction, routing).
No SIEM vendor lock-in. Companion: `engineering/se-arch` (OTel), `engineering/llm-ai` (span redact), `security/controls`.

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

## Mental model

Catalog ECS-like dotted fields; reject unknown names in strict mode.

Focus: host/process/url/http catalog + validate.

## Diagram

```text
  field catalog
    host.name / process.pid / url.path / http.request.method
       |
       v
  validate(record fields) -> Ok | UnknownField
```

## Labs

- `04-01` — Field catalog (`lab_04_01_field_catalog`)
- `04-02` — Validate fields (`lab_04_02_validate_fields`)

```bash
make lab 04-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep fail-closed / no-silent-drop discipline?
3. Is every FIDELITY claim honest (sketch ≠ production SDK)?

## Standards

- **PRIMARY:** Elastic Common Schema (ECS) field concepts (vocabulary, not lock-in)
- See also track [REFERENCES.md](../REFERENCES.md)
