# 00 — Health monitoring mindset

> **FIDELITY:** Teaching sketch — taxonomy of signals; not a live observability stack.

## Mental model

Separate health probes, metrics, and logs; drive ops by golden signals.

## Diagram

```text
client / kubelet / scraper
     │
     ├─► /healthz  (liveness / readiness / startup)
     ├─► /metrics  (counters · gauges · histograms)
     └─► logs / traces  (events · spans)
               │
               ▼
     golden signals: latency · traffic · errors · saturation
```

## Labs

- `00-01` — Health vs metrics vs logs (`lab_00_01_health_vs_metrics_vs_logs`)
- `00-02` — Golden signals (`lab_00_02_golden_signals`)

```bash
make lab 00-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. What fails in production if you skip this contract?
3. How does this relate to companion tracks (k8s probes / SRE / gateway / logging)?

## Standards

- **PRIMARY: Google SRE workbook (golden signals); OpenTelemetry metrics concepts**
- Full map: [REFERENCES.md](../REFERENCES.md)
