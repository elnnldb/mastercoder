# 12 — Clock skew timestamp normalize

Host-testable **unified format logging** (structured schemas, correlation, redaction, routing).
No SIEM vendor lock-in. Companion: `engineering/se-arch` (OTel), `engineering/llm-ai` (span redact), `security/controls`.

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

## Mental model

Prefer wall for logs; reject timestamps beyond allowed future skew.

Focus: mono vs wall; reject future skew.

## Diagram

```text
  wall_ts / mono_ts
       │
       ▼
  normalize vs now + max_skew
       │
       ├── ok → use wall
       └── future > skew → Reject
```

## Labs

- `12-01` — Mono vs wall (`lab_12_01_mono_vs_wall`)
- `12-02` — Reject future skew (`lab_12_02_reject_future_skew`)

```bash
make lab 12-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep fail-closed / no-silent-drop discipline?
3. Is every FIDELITY claim honest (sketch ≠ production SDK)?

## Standards

- **PRIMARY:** OTel / distributed systems clock skew practice
- See also track [REFERENCES.md](../REFERENCES.md)
