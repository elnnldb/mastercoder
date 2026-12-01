# 06 — Descriptors & Metaclasses

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.


## Diagram

```text
attr access ──▶ data descriptor (__get__/__set__)
  class creation ──▶ metaclass __new__/__init__
  type(name, bases, ns)
```

## Labs

- `lab_06_01_typed_descriptor` — Data descriptors
- `lab_06_02_registry_meta` — Metaclass registry

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 06` or `pytest 06-descriptors-metaclasses/ -q`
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
