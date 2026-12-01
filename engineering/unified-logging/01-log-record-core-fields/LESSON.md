# 01 — Log record core fields

Host-testable **unified format logging** (structured schemas, correlation, redaction, routing).
No SIEM vendor lock-in. Companion: `engineering/se-arch` (OTel), `engineering/llm-ai` (span redact), `security/controls`.

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

## Mental model

Every emit needs a stable core: timestamp, severity, message, service, environment.

Focus: ts, level, msg, service, env.

## Diagram

```text
  event
       |
       v
  LogRecord { ts, level, msg, service, env }
       |
       v
  validate required -> Ok | Err
```

## Labs

- `01-01` — Build core record (`lab_01_01_build_core_record`)
- `01-02` — Required fields gate (`lab_01_02_required_fields_gate`)

```bash
make lab 01-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep fail-closed / no-silent-drop discipline?
3. Is every FIDELITY claim honest (sketch ≠ production SDK)?

## Standards

- **PRIMARY:** OpenTelemetry Logs (resource/service); ECS @timestamp / message concepts
- See also track [REFERENCES.md](../REFERENCES.md)
