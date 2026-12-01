# 15 — Scrape interval staleness

> **FIDELITY:** Staleness marker sketch — not full PromQL stale marker semantics.

## Mental model

If last scrape age exceeds interval × factor, mark the series stale.

## Diagram

```text
last_scrape_at
     │
age = now - last
     │
age > interval * stale_factor?
     │ yes → STALE
     │ no  → FRESH
```

## Labs

- `15-01` — Scrape interval model (`lab_15_01_scrape_interval_model`)
- `15-02` — Stale metric detection (`lab_15_02_stale_metric_detect`)

```bash
make lab 15-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. What fails in production if you skip this contract?
3. How does this relate to companion tracks (k8s probes / SRE / gateway / logging)?

## Standards

- **PRIMARY: Prometheus scrape / staleness concepts**
- Full map: [REFERENCES.md](../REFERENCES.md)
