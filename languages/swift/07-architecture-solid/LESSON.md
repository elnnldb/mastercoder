# 07 — Architecture & SOLID

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.


## Diagram

```text
Client ──▶ Port/Interface
              │
     ┌────────┼────────┐
     ▼        ▼        ▼
  Impl A   Impl B   Mock
  (SRP: one reason to change; DIP: depend on abstractions)
```

## Labs

- `Lab0701PortsAdapters` — Ports & adapters
- `Lab0702ISPStrategies` — ISP strategies

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 07` or `swift test --filter 07`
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

**PRIMARY:** [The Swift Programming Language](https://docs.swift.org/swift-book/documentation/the-swift-programming-language/) + [Swift Evolution](https://github.com/apple/swift-evolution).
Track catalog: [REFERENCES.md](../REFERENCES.md).
