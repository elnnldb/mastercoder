# 11 — Batch flush backpressure

Host-testable **unified format logging** (structured schemas, correlation, redaction, routing).
No SIEM vendor lock-in. Companion: `engineering/se-arch` (OTel), `engineering/llm-ai` (span redact), `security/controls`.

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

## Mental model

Bounded queue + flush; accepted-then-dropped needs a metric.

Focus: queue cap; explicit drop counter.

## Diagram

```text
  accept?
       │
       ├── queue < cap → enqueue
       └── full → drop_counter++ (explicit)
              │
              ▼
           flush batch
```

## Labs

- `11-01` — Queue cap (`lab_11_01_queue_cap`)
- `11-02` — Drop counter (`lab_11_02_drop_counter`)

```bash
make lab 11-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep fail-closed / no-silent-drop discipline?
3. Is every FIDELITY claim honest (sketch ≠ production SDK)?

## Standards

- **PRIMARY:** Backpressure / bounded buffer industry practice
- See also track [REFERENCES.md](../REFERENCES.md)
