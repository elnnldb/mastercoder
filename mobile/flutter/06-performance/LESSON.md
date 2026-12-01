# 06 — Performance

Profile before folklore. Rebuild scope and virtualization are the real levers.

## Mental model

```
Listen to the slice you need
RepaintBoundary isolates paint
ListView.builder virtualizes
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

Study 06-01…06-03. Tick must not rebuild TitleView; list builds << 1000.

```bash
./scripts/run-lab.sh 06-01
```

## What You Should See

buildCount stable on tick; RepaintBoundary present; #999 absent.

## Explanation

ListenableBuilder on title only. Boundary splits layers. builder builds visible window.

## Common Mistakes

Listening to whole model; ListView(children: huge); skipping keys in lists.

## Extra Credit / Hard Mode

DevTools rebuild timeline screenshot; HARD MODE 06-01.

After green: delete function/widget bodies (keep signatures + tests), wait 48h, re-implement **blind** until green again. That is the hard way.

## Checkpoint

1. How does TitleView ignore tick?
2. What does RepaintBoundary buy?
3. Why is ListView(children:) dangerous?

## Standards

**PRIMARY:** Flutter framework docs + [Flutter style guide](https://github.com/flutter/flutter/wiki/Style-Guide-for-Flutter-Repo); language floor = Dart spec.
Track catalog: [REFERENCES.md](../REFERENCES.md).
