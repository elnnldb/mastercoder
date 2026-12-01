# 00 — Widget tree & elements

If you cannot predict when an Element is updated vs recreated, you do not own Flutter.

## Mental model

```
Widget = immutable config
Element = identity in the tree
RenderObject = layout + paint + hit-test
```

## Diagram

```text
  Widget (immutable config)
       │ inflate / update
       ▼
  Element ──► RenderObject
       │
       ▼
  layout → paint → composite
```

## Do This

Study filled `lib/lab_00_0*.dart`. Run `./scripts/run-lab.sh 00-01` … `00-03`. Trace key reuse vs new key. Then HARD MODE wipe bodies.

```bash
./scripts/run-lab.sh 00-01
```

## What You Should See

All three labs green. Same key keeps count across label change; const badge canonical; SafeLoader ignores post-dispose.

## Explanation

`build()` returns new Widgets; reconcile by runtimeType+key. `const` enables canonicalization. After `await`, gate on `mounted`.

## Common Mistakes

Mutating fields on StatelessWidget; recreating Futures in build; setState after dispose; skipping keys on reorder.

## Extra Credit / Hard Mode

Draw Widget→Element→RenderObject for Text+FAB. Blind redo 00-03 in 48h.

After green: delete function/widget bodies (keep signatures + tests), wait 48h, re-implement **blind** until green again. That is the hard way.

## Checkpoint

1. What stays alive when only Widget config changes?
2. When do keys force a new Element?
3. When is mounted required after await?

## Standards

**PRIMARY:** Flutter framework docs + [Flutter style guide](https://github.com/flutter/flutter/wiki/Style-Guide-for-Flutter-Repo); language floor = Dart spec.
Track catalog: [REFERENCES.md](../REFERENCES.md).
