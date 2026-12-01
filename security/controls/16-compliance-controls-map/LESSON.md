# 16 — Compliance controls map

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
All examples are **defensive** — secure coding, detection, hardening.

## Diagram

```text
  acquire image
       │
       ▼
  verify hash
       │
       ▼
  parse / carve / timeline
```

## Labs

- `lab_16_01_control_map` — Control → evidence map
- `lab_16_02_gap_report` — Compliance gap report

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 16` or `cargo test 16-compliance-controls-map/ -q`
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

- Primary: NIST SP 800-53 / ISO/IEC 27001 / PCI DSS (high-level)
- Full map: [REFERENCES.md](../REFERENCES.md)
