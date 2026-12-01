# 01 — Layout & constraints

Constraints go down; sizes go up. Fight the framework and you lose.

## Mental model

```
Parent passes BoxConstraints
Child picks a size within them
Flex distributes free space by flex factors
```

## Diagram

```text
  parent constraints
       │
       ▼
  child size / position
       │
       ▼
  paint / hit-test
```

## Do This

Study 01-01…01-03. Run labs. Force a tight box, Expanded row, CornerLayout. Wipe and rebuild.

```bash
./scripts/run-lab.sh 01-01
```

## What You Should See

TightBox 48×48; flex 1:2 → 100/200; corners at (0,0) and (180,80).

## Explanation

Tight constraints min==max. Expanded takes remaining space. CustomMultiChildLayout positions by id.

## Common Mistakes

Expanded outside Flex; unbounded Row in scroll; forgetting LayoutId keys.

## Extra Credit / Hard Mode

Implement a third corner id; HARD MODE redo 01-02 math blind.

After green: delete function/widget bodies (keep signatures + tests), wait 48h, re-implement **blind** until green again. That is the hard way.

## Checkpoint

1. What does isTight mean?
2. How does flexDistribute treat flex 0?
3. When do you need MultiChildLayoutDelegate?

## Standards

**PRIMARY:** Flutter framework docs + [Flutter style guide](https://github.com/flutter/flutter/wiki/Style-Guide-for-Flutter-Repo); language floor = Dart spec.
Track catalog: [REFERENCES.md](../REFERENCES.md).
