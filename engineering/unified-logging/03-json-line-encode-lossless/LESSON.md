# 03 — JSON line encode lossless

Host-testable **unified format logging** (structured schemas, correlation, redaction, routing).
No SIEM vendor lock-in. Companion: `engineering/se-arch` (OTel), `engineering/llm-ai` (span redact), `security/controls`.

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

## Mental model

NDJSON lines with stable key order; required fields never silently omitted.

Focus: stable field order; no silent drop.

## Diagram

```text
  LogRecord
       |
       v
  encode_json_line (ordered keys)
       |
       +-- required present -> JSON line
       +-- missing required -> Err (no silent drop)
```

## Labs

- `03-01` — Encode ordered JSON (`lab_03_01_encode_ordered_json`)
- `03-02` — No silent drop (`lab_03_02_no_silent_drop`)

```bash
make lab 03-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep fail-closed / no-silent-drop discipline?
3. Is every FIDELITY claim honest (sketch ≠ production SDK)?

## Standards

- **PRIMARY:** JSON RFC 8259; NDJSON / JSON Lines industry practice
- See also track [REFERENCES.md](../REFERENCES.md)
