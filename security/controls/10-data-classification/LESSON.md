# 10 — Data classification

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
All examples are **defensive** — secure coding, detection, hardening.

## Diagram

```text
  asset / DFD
       │
       ▼
  STRIDE / abuse cases
       │
       ▼
  controls → verify in CI / review
```

## Labs

- `lab_10_01_classify_label` — Classify data labels
- `lab_10_02_handling_rules` — Handling rules by class

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 10` or `cargo test 10-data-classification/ -q`
3. Study implementations + comments line by line.
4. Wipe function/method bodies (keep signatures + tests).
5. Reimplement blind until green; explain aloud.
6. 48h later: HARD MODE redo.

## Common Mistakes

- Skimming green tests without reconstructing the design.
- Treating allowlists as optional.
- Logging secrets “just for debug.”

## Extra Credit / Hard Mode

Delete every lab body in this module. Rebuild from the test contracts only.

## Standards

- Primary: NIST SP 800-60 / ISO/IEC 27001 (high-level)
- Full map: [REFERENCES.md](../REFERENCES.md)
