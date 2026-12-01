# 16 — Observability

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.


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

- `lab_16_01_contextvars_correlation` — Request-scoped correlation via contextvars
- `lab_16_02_counters_timers` — Counters/timers metrics façade (structlog-style fields)

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 16` or `pytest 16-observability/ -q`
3. Study implementations + comments line by line.
4. Wipe function/method bodies (keep signatures + tests).
5. Reimplement blind until green; explain aloud.
6. 48h later: HARD MODE redo.

## Common Mistakes

- Logging without correlation IDs — cannot join request trails.
- Global mutable metrics without labels — aggregates lie.
- Forgetting to reset contextvars after a request.

## Extra Credit / Hard Mode

Delete every lab body in this module. Rebuild from the test contracts only.

## Standards

**PRIMARY:** [Python Language Reference](https://docs.python.org/3/reference/) + key PEPs (8, 484, 492, 572, packaging).
Track catalog: [REFERENCES.md](../REFERENCES.md).
