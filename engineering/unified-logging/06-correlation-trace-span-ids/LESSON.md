# 06 — Correlation trace/span ids

Host-testable **unified format logging** (structured schemas, correlation, redaction, routing).
No SIEM vendor lock-in. Companion: `engineering/se-arch` (OTel), `engineering/llm-ai` (span redact), `security/controls`.

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

## Mental model

Bind logs to traces and requests so one incident stitches together.

Focus: trace_id/span_id/request_id binding.

## Diagram

```text
  request
       │
       ├── trace_id (16 bytes hex)
       ├── span_id  (8 bytes hex)
       └── request_id
              │
              ▼
         LogRecord.correlation
```

## Labs

- `06-01` — Bind trace/span (`lab_06_01_bind_trace_span`)
- `06-02` — Request id bind (`lab_06_02_request_id_bind`)

```bash
make lab 06-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep fail-closed / no-silent-drop discipline?
3. Is every FIDELITY claim honest (sketch ≠ production SDK)?

## Standards

- **PRIMARY:** W3C Trace Context; OpenTelemetry correlation
- See also track [REFERENCES.md](../REFERENCES.md)
