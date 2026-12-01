# 10 — Multi-sink routing

Host-testable **unified format logging** (structured schemas, correlation, redaction, routing).
No SIEM vendor lock-in. Companion: `engineering/se-arch` (OTel), `engineering/llm-ai` (span redact), `security/controls`.

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

## Mental model

Route by level/service; a default sink is mandatory.

Focus: level/service → sink; default sink required.

## Diagram

```text
  record
       │
       ▼
  match rules (level, service)
       │
       ├── hit → named sink
       └── miss → DEFAULT sink (required)
```

## Labs

- `10-01` — Route by level/service (`lab_10_01_route_by_level_service`)
- `10-02` — Default sink required (`lab_10_02_default_sink_required`)

```bash
make lab 10-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep fail-closed / no-silent-drop discipline?
3. Is every FIDELITY claim honest (sketch ≠ production SDK)?

## Standards

- **PRIMARY:** Industry multi-sink logging (no vendor SIEM lock-in)
- See also track [REFERENCES.md](../REFERENCES.md)
