# 05 — Keys & lifecycle

Without keys, reorder swaps State. Without dispose, controllers leak forever.

## Mental model

```
ValueKey pins identity
GlobalKey reaches FormState
Dispose controllers/focus you own
```

## Diagram

```text
  Element tree
       │ update with Key
       ├── same Key → reuse element/state
       └── new Key → drop old, inflate new
```

## Do This

Study 05-01…05-03. Preserve text on swap; validate form; disposedCleanly.

```bash
./scripts/run-lab.sh 05-01
```

## What You Should See

alpha survives reorder; submitted: Ada; clean dispose.

## Explanation

Key on State-ful child preserves Element. GlobalKey is escape hatch. dispose before super.

## Common Mistakes

Keying by index; validating without FormState; disposing after super.

## Extra Credit / Hard Mode

ObjectKey vs ValueKey essay; HARD MODE 05-01.

After green: delete function/widget bodies (keep signatures + tests), wait 48h, re-implement **blind** until green again. That is the hard way.

## Checkpoint

1. ValueKey vs GlobalKey?
2. When is GlobalKey justified?
3. Order of dispose vs super.dispose?

## Standards

**PRIMARY:** Flutter framework docs + [Flutter style guide](https://github.com/flutter/flutter/wiki/Style-Guide-for-Flutter-Repo); language floor = Dart spec.
Track catalog: [REFERENCES.md](../REFERENCES.md).
