# 12 — XP & engineering

TDD the pure function. Refactor bool soup. YAGNI the framework zoo.

## Mental model

```
Red→green→refactor
Exclusive status labels
Second-use rule
```

## Diagram

```text
  state change
       │
       ▼
  rebuild / diff widget|view tree
       │
       ▼
  render / commit
```

## Do This

Study 12-01/12-02; complete written 12-03 Answers. Blind redo badgeLabel.

```bash
./scripts/run-lab.sh 12-01
```

## What You Should See

badge thresholds; statusLabel idle/loading/data/error; Answers filled.

## Explanation

Pure functions TDD cleanly. Exclusive states beat parallel bools. Libraries wait for second use.

## Common Mistakes

Framework before problem; leaving loading&&error possible; skipping written kata.

## Extra Credit / Hard Mode

Property test badgeLabel; HARD MODE wipe 12-02.

After green: delete function/widget bodies (keep signatures + tests), wait 48h, re-implement **blind** until green again. That is the hard way.

## Checkpoint

1. What is 99+ cutoff?
2. Can loading and error both be true after refactor?
3. When is Riverpod not YAGNI?

## Standards

**PRIMARY:** Flutter framework docs + [Flutter style guide](https://github.com/flutter/flutter/wiki/Style-Guide-for-Flutter-Repo); language floor = Dart spec.
Track catalog: [REFERENCES.md](../REFERENCES.md).
