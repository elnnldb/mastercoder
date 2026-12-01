# 08 — SLI definition

> **FIDELITY:** Ratio math on fixture counters — not a live PromQL engine.

## Mental model

An SLI is a ratio of good events over valid events from counters.

## Diagram

```text
good_total ─────────┐
                    ▼
           SLI = good / valid
                    ▲
valid_total ────────┘
availability | latency-good
```

## Labs

- `08-01` — Availability ratio from counters (`lab_08_01_availability_ratio`)
- `08-02` — Latency success ratio (`lab_08_02_latency_success_ratio`)

```bash
make lab 08-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. What fails in production if you skip this contract?
3. How does this relate to companion tracks (k8s probes / SRE / gateway / logging)?

## Standards

- **PRIMARY: Google SRE workbook (SLI)**
- Full map: [REFERENCES.md](../REFERENCES.md)
