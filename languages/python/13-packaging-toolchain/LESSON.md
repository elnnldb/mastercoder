# 13 — Packaging & Toolchain

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.


## Diagram

```text
pyproject.toml ──▶ build ──▶ wheel/sdist
  venv · pip/uv · ruff/mypy · pytest
```

## Labs

- `lab_13_01_semver_parse` — Semver parsing & bump
- `lab_13_02_entry_points` — Console entry points sketch

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 13` or `pytest 13-packaging-toolchain/ -q`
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
