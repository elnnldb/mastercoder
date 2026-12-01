# 06 — Metrics counter / gauge / histogram

> **FIDELITY:** Prometheus-style metric IR — not a full client library or TSDB.

## Mental model

Counters only increase; gauges go up/down; histograms bucket observations.

## Diagram

```text
MetricFamily { name, help, type, samples[] }
     │
     ├─ Counter   Δ ≥ 0
     ├─ Gauge     any float
     └─ Histogram buckets + sum + count
labels: {key=value,...} attached per sample
```

## Labs

- `06-01` — IR metric types (`lab_06_01_metric_ir_types`)
- `06-02` — Label sets (`lab_06_02_label_sets`)

```bash
make lab 06-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. What fails in production if you skip this contract?
3. How does this relate to companion tracks (k8s probes / SRE / gateway / logging)?

## Standards

- **PRIMARY: Prometheus / OpenMetrics metric types; OpenTelemetry metrics concepts**
- Full map: [REFERENCES.md](../REFERENCES.md)
