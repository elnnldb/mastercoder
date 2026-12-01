# 14 — Audit vs app log split

Host-testable **unified format logging** (structured schemas, correlation, redaction, routing).
No SIEM vendor lock-in. Companion: `engineering/se-arch` (OTel), `engineering/llm-ai` (span redact), `security/controls`.

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

## Mental model

Split audit from app logs; audit chain is append + hash-link sketch.

Focus: tamper-evident append sketch for audit.

## Diagram

```text
  event
       │
       ├── App  → mutable/app sink
       └── Audit → append-only chain
                    prev_hash → hash(entry)
```

## Labs

- `14-01` — Split channels (`lab_14_01_split_channels`)
- `14-02` — Tamper-evident append (`lab_14_02_tamper_evident_append`)

```bash
make lab 14-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep fail-closed / no-silent-drop discipline?
3. Is every FIDELITY claim honest (sketch ≠ production SDK)?

## Standards

- **PRIMARY:** Audit logging practice; companion security/controls
- See also track [REFERENCES.md](../REFERENCES.md)
