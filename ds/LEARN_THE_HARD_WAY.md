# Learn the Hard Way — DS Master

This track is **not** a puzzle dump of empty `todo!()` stubs.
Every lab is a **complete, annotated example** you study, run, then earn.

## The loop (non-negotiable)

```
1. READ   LESSON.md + the lab's module docs (WHY / EXAMPLE / COMPLEXITY)
2. RUN    cargo lab XX-YY   → should be GREEN (reference solution present)
3. TRACE  predict each line; draw the invariant / pointer / DP state
4. BLANK  delete function bodies (keep signatures + tests)
5. BUILD  re-implement without looking until green again
6. TEACH  explain aloud; check progress/TRACK.md
7. WAIT   48h → blind redo of the hardest lab in the module
```

If you only read solutions, you did not learn. If you never read a worked example, you flail.
**Hardcore = example → understanding → deletion → reconstruction.**

## What “filled TODO” means here

Each lab file contains:

| Section | Purpose |
|---------|---------|
| WHY | When this idea shows up in contests / production |
| WORKED EXAMPLE | Concrete input, steps, output |
| COMPLEXITY | Time / space you must be able to state |
| Implementation | Complete reference code with teaching comments |
| Tests | Contract — do not weaken |

## Expert bar

- Green tests twice: once on reference, once on your rebuild
- Checkpoint questions in `LESSON.md` answered without scrolling
- Capstone crates use *your* re-implementations, not copy-paste from labs
