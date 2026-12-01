# 07 — Prometheus text exposition sketch

> **FIDELITY:** Text exposition encoder sketch — not wire-guaranteed against every scraper quirk.

## Mental model

Exposition is HELP + TYPE + sample lines; order and escaping matter.

## Diagram

```text
# HELP http_requests_total ...
# TYPE http_requests_total counter
http_requests_total{method="GET"} 42
     │
     ▼
scrape pulls text → samples
```

## Labs

- `07-01` — HELP/TYPE lines (`lab_07_01_help_type_lines`)
- `07-02` — Sample line encode (`lab_07_02_sample_line_encode`)

```bash
make lab 07-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. What fails in production if you skip this contract?
3. How does this relate to companion tracks (k8s probes / SRE / gateway / logging)?

## Standards

- **PRIMARY: Prometheus exposition format; OpenMetrics**
- Full map: [REFERENCES.md](../REFERENCES.md)
