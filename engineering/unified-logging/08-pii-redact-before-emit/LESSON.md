# 08 — PII redact before emit

Host-testable **unified format logging** (structured schemas, correlation, redaction, routing).
No SIEM vendor lock-in. Companion: `engineering/se-arch` (OTel), `engineering/llm-ai` (span redact), `security/controls`.

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

## Mental model

Redact before emit. Secrets never appear in sinks.

Focus: pattern redact; never log secrets.

## Diagram

```text
  raw fields
       │
       ▼
  redact PII + secrets
       │
       ▼
  emit-safe record
```

## Labs

- `08-01` — Pattern redact (`lab_08_01_pattern_redact`)
- `08-02` — Never log secrets (`lab_08_02_never_log_secrets`)

```bash
make lab 08-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep fail-closed / no-silent-drop discipline?
3. Is every FIDELITY claim honest (sketch ≠ production SDK)?

## Standards

- **PRIMARY:** OWASP Logging Cheat Sheet (high-level); companion security/controls
- See also track [REFERENCES.md](../REFERENCES.md)
