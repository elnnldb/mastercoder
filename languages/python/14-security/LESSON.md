# 14 — Security

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.


## Diagram

```text
Trust boundary
  untrusted input ──▶ validate/sanitize ──▶ core logic
                         │
                    deny by default
  secrets → vault/env (never repo) · least privilege
```

## Labs

- `lab_14_01_untrusted_parse` — Untrusted input bounds
- `lab_14_02_secret_redact` — Secret redaction

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 14` or `pytest 14-security/ -q`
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
