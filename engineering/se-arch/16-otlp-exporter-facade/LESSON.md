# 16 — OTLP exporter façade

> **FIDELITY:** Teaching sketch / host façade — synthetic OTLP-like JSON; **not** wire-compatible with OpenTelemetry protobuf/gRPC collectors unless a lab explicitly says otherwise.

Without a batch→request boundary and a fail-closed endpoint gate, apps either drop telemetry silently or hammer collectors with unbounded retries.

## Mental model

- App emits spans/metrics into a batch.
- Exporter builds an OTLP-like export request and applies retry/backoff gates.
- Missing endpoint fails closed — refuse export rather than pretend success.

## Diagram

```text
  app
   │  emit span / metric
   ▼
  batch  ──►  exporter  ──►  collector
               │                ▲
               │  retry/backoff │
               └────────────────┘
               fail-closed if endpoint missing
```

## Labs

- `16-01` — Span/metric batch → export request + retry/backoff (`lab_16_01_batch_export_request`)
- `16-02` — Fail-closed when endpoint missing (`lab_16_02_fail_closed_endpoint`)

```bash
make lab 16-01
```

## Checkpoint

1. What fields belong on the export request vs stay in-process?
2. Why fail closed on a missing endpoint instead of no-op success?
3. How does exponential backoff interact with `max_attempts`?

## Standards

- **PRIMARY:** [OpenTelemetry Specification](https://opentelemetry.io/docs/specs/otel/) (OTLP exporter concepts)
- See also track [REFERENCES.md](../REFERENCES.md)
