# 07 — Context propagation baggage

Host-testable **unified format logging** (structured schemas, correlation, redaction, routing).
No SIEM vendor lock-in. Companion: `engineering/se-arch` (OTel), `engineering/llm-ai` (span redact), `security/controls`.

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

## Mental model

Extract W3C-like headers; inject into outbound + log fields.

Focus: extract/inject correlation headers → log fields.

## Diagram

```text
  inbound headers
       │
       ▼
  extract → CorrelationCtx
       │
       ├── inject outbound headers
       └── stamp log fields
```

## Labs

- `07-01` — Extract headers (`lab_07_01_extract_headers`)
- `07-02` — Inject to logs (`lab_07_02_inject_to_logs`)

```bash
make lab 07-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep fail-closed / no-silent-drop discipline?
3. Is every FIDELITY claim honest (sketch ≠ production SDK)?

## Standards

- **PRIMARY:** W3C Trace Context (traceparent); baggage concepts
- See also track [REFERENCES.md](../REFERENCES.md)
