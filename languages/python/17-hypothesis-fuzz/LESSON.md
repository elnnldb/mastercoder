# 17 — Hypothesis-style Property / Fuzz Tests

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.


## Diagram

```text
@given(strategies) ──▶ many examples
  shrink failing input → minimal repro
  properties over examples
```

## Labs

- `lab_17_01_property_helpers` — Pure-Python property helpers (strategies + forall)
- `lab_17_02_fuzz_invariants` — Fuzz invariants against sort / parse

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 17` or `pytest 17-hypothesis-fuzz/ -q`
3. Study implementations + comments line by line.
4. Wipe function/method bodies (keep signatures + tests).
5. Reimplement blind until green; explain aloud.
6. 48h later: HARD MODE redo.

## Common Mistakes

- Only example tests — miss entire classes of inputs.
- Shrinking ignored — hard to debug failures.
- Properties that restate the implementation.

## Extra Credit / Hard Mode

Delete every lab body in this module. Rebuild from the test contracts only.
 Optional: swap helpers for real `hypothesis` strategies.

## Standards

**PRIMARY:** [Python Language Reference](https://docs.python.org/3/reference/) + key PEPs (8, 484, 492, 572, packaging).
Track catalog: [REFERENCES.md](../REFERENCES.md).
