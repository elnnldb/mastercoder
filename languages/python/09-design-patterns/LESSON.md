# 09 — Design Patterns

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.


## Diagram

```text
Intent → choose pattern → structure → tradeoffs
  Creational: Factory / Builder / Singleton*
  Structural: Adapter / Decorator / Facade
  Behavioral: Strategy / Observer / Command
  (*prefer DI over global singleton)
```

## Labs

- `lab_09_01_builder_state` — Builder + type-state sketch
- `lab_09_02_middleware_chain` — Middleware / Chain of Responsibility

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 09` or `pytest 09-design-patterns/ -q`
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
