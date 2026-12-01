# 19 — Observability Facades (Spans & Metrics)

Production services need **spans** and **metrics** even before you wire a real OTel exporter.
Own the in-process contract; exporters become adapters.

## Mental model

```
span enter → attributes → events → end (status)
counter  → add(n)
histogram → record(value) → buckets / count / sum
```

## Rules

- Spans are trees: children inherit a parent id; unfinished spans are bugs.
- Counters only go up; gauges are a different story (not this module).
- Histograms store observations; buckets are for latency percentiles later.
- Keep façades sync and testable — no network in unit tests.


## Diagram

```text
span.start ──▶ work ──▶ span.end
       │                    │
    attributes           status/events
  counter.inc · histogram.record · gauge.set
```

## Labs

- `19-01` — Span façade (enter / attribute / end)
- `19-02` — Counter registry
- `19-03` — Histogram (count + sum + buckets)

## Checkpoint

1. Why is an unfinished span worse than no span?
2. What breaks if counters can decrease?

## Standards

**PRIMARY:** [The Rust Reference](https://doc.rust-lang.org/reference/).
Track catalog: [REFERENCES.md](../REFERENCES.md).
