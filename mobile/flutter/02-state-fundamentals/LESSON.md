# 02 — State fundamentals

Derived state stored twice will drift. One source of truth — always.

## Mental model

```
setState dirty Element
InheritedWidget registers dependents
ValueNotifier + ListenableBuilder scopes rebuilds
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

Study 02-01…02-03. Match finders (`x2=2`, Icons.add, `n=`). Dispose notifiers.

```bash
./scripts/run-lab.sh 02-01
```

## What You Should See

Counter doubles; CountScope notifies; NotifierCounter dispose clean.

## Explanation

Derive in getters. dependOnInheritedWidgetOfExactType. Dispose what you create.

## Common Mistakes

Storing doubleValue; of() without depend; leaking ValueNotifier.

## Extra Credit / Hard Mode

Replace setState counter with ValueNotifier only — HARD MODE.

After green: delete function/widget bodies (keep signatures + tests), wait 48h, re-implement **blind** until green again. That is the hard way.

## Checkpoint

1. Why not store derived state?
2. What does updateShouldNotify control?
3. Who calls notifier.dispose?

## Standards

**PRIMARY:** Flutter framework docs + [Flutter style guide](https://github.com/flutter/flutter/wiki/Style-Guide-for-Flutter-Repo); language floor = Dart spec.
Track catalog: [REFERENCES.md](../REFERENCES.md).
