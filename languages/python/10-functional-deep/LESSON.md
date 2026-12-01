# 10 — Functional Deep

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.


## Diagram

```text
value ──▶ map ──▶ filter ──▶ fold → result
  pure f(x) · compose g∘f · immutable data
  effects at the edges, not in the core
```

## Labs

- `lab_10_01_option_result` — Option/Result ADTs
- `lab_10_02_compose_pipeline` — Pure compose pipelines

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 10` or `pytest 10-functional-deep/ -q`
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
