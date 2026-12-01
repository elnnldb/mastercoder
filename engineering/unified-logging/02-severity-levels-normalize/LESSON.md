# 02 — Severity levels normalize

Host-testable **unified format logging** (structured schemas, correlation, redaction, routing).
No SIEM vendor lock-in. Companion: `engineering/se-arch` (OTel), `engineering/llm-ai` (span redact), `security/controls`.

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

## Mental model

Normalize vendor/synonym levels into a closed set; reject unknowns.

Focus: trace→fatal map; reject unknown.

## Diagram

```text
  "warn" / "WARNING" / "4"
       |
       v
  normalize -> Trace..Fatal | RejectUnknown
```

## Labs

- `02-01` — Trace→fatal map (`lab_02_01_trace_to_fatal_map`)
- `02-02` — Reject unknown level (`lab_02_02_reject_unknown_level`)

```bash
make lab 02-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep fail-closed / no-silent-drop discipline?
3. Is every FIDELITY claim honest (sketch ≠ production SDK)?

## Standards

- **PRIMARY:** RFC 5424 severity concepts; OTel severity number vocabulary
- See also track [REFERENCES.md](../REFERENCES.md)
