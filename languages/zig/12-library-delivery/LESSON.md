# 12 — Library Delivery

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.


## Diagram

```text
src ──▶ build ──▶ package ──▶ registry
                 │         │
              version    API surface
              semver     (public vs internal)
```

## Labs

- `lab_12_01_api_surface` — Public API allowlist
- `lab_12_02_semver` — Semver bump

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 12` or `zig build test` / per-file `zig test`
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

**PRIMARY:** [Zig Language Reference](https://ziglang.org/documentation/master/) (pin to your toolchain version).
Track catalog: [REFERENCES.md](../REFERENCES.md).
