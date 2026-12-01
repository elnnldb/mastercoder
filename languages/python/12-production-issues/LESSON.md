# 12 — Production Issues

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.


## Diagram

```text
Symptom → measure → hypothesize → fix → verify
  ┌─────────┐   ┌──────┐   ┌───────┐
  │ latency │   │ CPU  │   │ leaks │
  │ errors  │──▶│ heap │──▶│ races │
  └─────────┘   └──────┘   └───────┘
  Reproduce locally · add guardrails · ship
```

## Labs

- `lab_12_01_retry_backoff` — Retry with jitter backoff
- `lab_12_02_partial_settle` — Partial failure settle

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 12` or `pytest 12-production-issues/ -q`
3. Study implementations + comments line by line.
4. Wipe function/method bodies (keep signatures + tests).
5. Reimplement blind until green; explain aloud.
6. 48h later: HARD MODE redo.

## Common Mistakes

- Skimming green tests without reconstructing the design.
- Weakening tests to match a broken mental model.
- Copy-pasting without predicting the next line.

## Extra Credit / Hard Mode

Delete every lab body in this module. Rebuild from the test contracts only.

## Standards

**PRIMARY:** [Python Language Reference](https://docs.python.org/3/reference/) + key PEPs (8, 484, 492, 572, packaging).
Track catalog: [REFERENCES.md](../REFERENCES.md).
