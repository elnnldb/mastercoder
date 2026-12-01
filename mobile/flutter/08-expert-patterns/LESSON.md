# 08 — Expert patterns

Compose, don't subclass. Overlays that forget remove() ghost-tap users.

## Mental model

```
Composition shells
InheritedNotifier
OverlayEntry lifecycle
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

Study 08-01…08-03. Loading shell; CounterScope; Show/Hide menu.

```bash
./scripts/run-lab.sh 08-01
```

## What You Should See

Progress when loading; 0→1 via notifier; menu appears/disappears.

## Explanation

AbsorbPointer + indicator. InheritedNotifier rebuilds on notify. remove entry in hide+dispose.

## Common Mistakes

Subclassing Button for loading; leaking OverlayEntry; of() without ancestor.

## Extra Credit / Hard Mode

Portal API sketch; HARD MODE 08-03.

After green: delete function/widget bodies (keep signatures + tests), wait 48h, re-implement **blind** until green again. That is the hard way.

## Checkpoint

1. Composition vs inheritance here?
2. Who disposes CounterNotifier?
3. What if OverlayEntry is not removed?

## Standards

**PRIMARY:** Flutter framework docs + [Flutter style guide](https://github.com/flutter/flutter/wiki/Style-Guide-for-Flutter-Repo); language floor = Dart spec.
Track catalog: [REFERENCES.md](../REFERENCES.md).
