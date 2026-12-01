# 13 — Schema version compat

Host-testable **unified format logging** (structured schemas, correlation, redaction, routing).
No SIEM vendor lock-in. Companion: `engineering/se-arch` (OTel), `engineering/llm-ai` (span redact), `security/controls`.

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

## Mental model

Migrate log schema versions explicitly; unknown versions fail closed.

Focus: v1→v2 migrate fields.

## Diagram

```text
  record v1 { message }
       │
       ▼
  migrate → v2 { msg, schema_version:2 }
       │
       ▼
  reject unknown version
```

## Labs

- `13-01` — V1→v2 migrate (`lab_13_01_v1_to_v2_migrate`)
- `13-02` — Unknown version reject (`lab_13_02_unknown_version_reject`)

```bash
make lab 13-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep fail-closed / no-silent-drop discipline?
3. Is every FIDELITY claim honest (sketch ≠ production SDK)?

## Standards

- **PRIMARY:** Schema evolution / SemVer-compat for log contracts
- See also track [REFERENCES.md](../REFERENCES.md)
