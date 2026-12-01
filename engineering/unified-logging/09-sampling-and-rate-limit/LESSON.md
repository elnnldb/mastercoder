# 09 — Sampling and rate limit

Host-testable **unified format logging** (structured schemas, correlation, redaction, routing).
No SIEM vendor lock-in. Companion: `engineering/se-arch` (OTel), `engineering/llm-ai` (span redact), `security/controls`.

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

## Mental model

Sample per key; count overflows — never silent discard without metric.

Focus: per-key sample; overflow metric.

## Diagram

```text
  event key=svc
       │
       ▼
  sample / rate gate
       │
       ├── keep → emit
       └── drop → overflow_metric++
```

## Labs

- `09-01` — Per-key sample (`lab_09_01_per_key_sample`)
- `09-02` — Overflow metric (`lab_09_02_overflow_metric`)

```bash
make lab 09-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep fail-closed / no-silent-drop discipline?
3. Is every FIDELITY claim honest (sketch ≠ production SDK)?

## Standards

- **PRIMARY:** OTel / SRE sampling practice (host sketch)
- See also track [REFERENCES.md](../REFERENCES.md)
