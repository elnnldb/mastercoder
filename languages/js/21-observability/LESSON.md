# 21 — Observability (Correlation + Counters)

Logs without a **correlation id** are noise. Metrics without a tiny **counter façade**
never ship. Own both before picking a vendor SDK.

## Mental model

```
withCorrelation(id, fn) → AsyncLocalStorage / context
getCorrelationId() → id | undefined
counters.inc(name, labels?) → monotonic series
```

## Rules

- Correlation id is ambient context — do not thread through every signature if ALS works.
- Generate ids at the edge (HTTP middleware); propagate to workers/logs.
- Counters only increase; label cardinality must stay bounded.
- Keep façades sync and testable with no exporter.


## Diagram

```text
request
    │
    ├─▶ trace/span (context)
    ├─▶ metrics (counters/histograms)
    └─▶ logs (structured + corr id)
         └─▶ backend / dashboard
```

## Labs

- `21-01` — Correlation id context
- `21-02` — Counter façade

## Checkpoint

1. Where is the correlation id created vs consumed?
2. Why is unbounded `userId` as a label dangerous?

## Standards

**PRIMARY:** [ECMA-262](https://tc39.es/ecma262/) (ECMAScript Language Specification).
Track catalog: [REFERENCES.md](../REFERENCES.md).
