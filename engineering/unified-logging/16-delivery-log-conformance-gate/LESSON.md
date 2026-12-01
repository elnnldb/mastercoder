# 16 — Delivery log conformance gate

Host-testable **unified format logging** (structured schemas, correlation, redaction, routing).
No SIEM vendor lock-in. Companion: `engineering/se-arch` (OTel), `engineering/llm-ai` (span redact), `security/controls`.

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

## Mental model

Release gate: required fields present and redact patterns clean.

Focus: required fields + redact gate for release.

## Diagram

```text
  candidate release logs
       │
       ├── required fields?
       └── redact clean (no secrets/PII)?
              │
              ├── all pass → ALLOW
              └── any fail → BLOCK
```

## Labs

- `16-01` — Required fields gate (`lab_16_01_required_fields_gate`)
- `16-02` — Redact release gate (`lab_16_02_redact_release_gate`)

```bash
make lab 16-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep fail-closed / no-silent-drop discipline?
3. Is every FIDELITY claim honest (sketch ≠ production SDK)?

## Standards

- **PRIMARY:** CI quality gates + OWASP logging hygiene
- See also track [REFERENCES.md](../REFERENCES.md)
