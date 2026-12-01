# 12 — Evidence handling / chain of custody

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

**Ethics:** You only assess systems you own or have written authorization for.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
This track is **authorized assessment methodology for defenders** — never an exploit kit.

## Diagram

```text
  message ──► H ──► digest
                 │
                 └── integrity / fingerprint (not encryption)
```

## Labs

- `lab_12_01_chain_of_custody` — Chain of custody for assessment artifacts
- `lab_12_02_evidence_hash_stub` — Evidence integrity hash stub

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 12`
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

- Primary: NIST SP 800-86 (evidence / forensic integration)
- Full map: [REFERENCES.md](../REFERENCES.md)
