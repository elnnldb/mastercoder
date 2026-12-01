# 02 — Methodology phases (PTES-like)

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

**Ethics:** You only assess systems you own or have written authorization for.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
This track is **authorized assessment methodology for defenders** — never an exploit kit.

## Diagram

```text
  authorized scope
       │
       ▼
  discover → test → evidence
       │
       ▼
  finding (severity / CVSS sketch) → retest
```

## Labs

- `lab_02_01_phase_machine` — PTES-like phase state machine
- `lab_02_02_phase_transition_rules` — Valid phase transition table

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 02`
3. Study implementations + comments line by line.
4. Wipe function/method bodies (keep signatures + tests).
5. Reimplement blind until green; explain aloud.
6. 48h later: HARD MODE redo.

## Common Mistakes

- Skipping the Rules of Engagement gate.
- Treating taxonomy labels as attack recipes.
- Confusing fixture analysis with live unauthorized scanning.

## Extra Credit / Hard Mode

Delete every lab body in this module. Rebuild from the test contracts only.

## Standards

- Primary: PTES Technical Guidelines
- Full map: [REFERENCES.md](../REFERENCES.md)
