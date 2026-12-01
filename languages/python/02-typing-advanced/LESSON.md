# 02 — Advanced Typing

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.


## Diagram

```text
Generic[T] · TypeVar · ParamSpec · TypedDict
  overload · Literal · Annotated
  gradual typing: hints ≠ runtime (usually)
```

## Labs

- `lab_02_01_generics_bounds` — Generics, bounds, TypeVar
- `lab_02_02_protocols_overload` — Protocol + overload mastery

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 02` or `pytest 02-typing-advanced/ -q`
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
