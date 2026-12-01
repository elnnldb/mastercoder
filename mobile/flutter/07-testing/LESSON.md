# 07 — Testing

Stable keys and async pumps are how CI clicks without flakes.

## Mental model

```
testWidgets + finders
pump after async
goldens for visual contracts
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

Study 07-01…07-03. Match ValueKey('name'), Icons.add, loading→Ada, golden badge.

```bash
./scripts/run-lab.sh 07-01
```

## What You Should See

All widget tests green; golden matches or updates intentionally.

## Explanation

enterText needs keyed fields. Completer + pump for async. Keep goldens tiny/deterministic.

## Common Mistakes

find.text ambiguous; forgetting pump; golden with time/locale noise.

## Extra Credit / Hard Mode

Add a negative test; HARD MODE rewrite 07-01 blind.

After green: delete function/widget bodies (keep signatures + tests), wait 48h, re-implement **blind** until green again. That is the hard way.

## Checkpoint

1. Why ValueKey for TextField?
2. When pump vs pumpAndSettle?
3. What belongs in a golden?

## Standards

**PRIMARY:** Flutter framework docs + [Flutter style guide](https://github.com/flutter/flutter/wiki/Style-Guide-for-Flutter-Repo); language floor = Dart spec.
Track catalog: [REFERENCES.md](../REFERENCES.md).
