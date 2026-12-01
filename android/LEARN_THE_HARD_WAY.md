# Learn the Hard Way — Android Master

This track is **not** a pile of empty `TODO()` stubs.
Every lab is a **complete, annotated example** you study, run, then earn.

## The loop (non-negotiable)

```
1. READ   LESSON.md + the lab header (WHY / WORKED EXAMPLE)
2. RUN    ./scripts/run-lab.sh XX-YY   → GREEN (reference present)
3. TRACE  lifecycle edges / Flow collect / error mapping — on paper
4. BLANK  delete function bodies (keep signatures + tests)
5. BUILD  re-implement without looking until green again
6. TEACH  explain aloud; check progress/TRACK.md
7. WAIT   48h → blind redo of the hardest lab in the module
```

Reading alone ≠ mastery. Coding without a worked example ≠ efficient hardcore.
**Hardcore = example → understanding → deletion → reconstruction.**

## What “filled lab” means here

| Section | Purpose |
|---------|---------|
| WHY | Production / platform reason this exists |
| WORKED EXAMPLE | Concrete values and the mental model |
| Implementation | Complete reference with teaching comments |
| Tests | Contract — do not weaken |
| HARD MODE | Blank + rebuild after 48h |

## Expert bar

- Green twice: reference run + your rebuild
- Checkpoint questions without scrolling
- Capstones (`projects/`) use *your* code, not lab copy-paste
- Host tests pass with `kotlinc` only — no emulator, no Android Studio

## Session commands

```bash
cd mastercoder/android
./scripts/run-lab.sh 00-01
make test
```
