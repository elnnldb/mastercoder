# 12 — Privacy / PII minimization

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

- `lab_12_01_mask_pii` — Mask PII fields
- `lab_12_02_retention_window` — Retention window gate

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 12` or `cargo test 12-privacy-minimization-pii/ -q`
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

- Primary: NIST SP 800-122 (PII confidentiality)
- Full map: [REFERENCES.md](../REFERENCES.md)
