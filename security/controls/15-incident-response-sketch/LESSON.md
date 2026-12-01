# 15 — Incident response sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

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

- `lab_15_01_severity_triage` — Incident severity triage
- `lab_15_02_containment_order` — Containment step order

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 15` or `cargo test 15-incident-response-sketch/ -q`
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

- Primary: NIST SP 800-61 Rev. 2
- Full map: [REFERENCES.md](../REFERENCES.md)
