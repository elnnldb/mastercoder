# 16 — Build & toolchain

Wrong flavor API and single-platform CI are silent shipping lies.

## Mental model

```
Flavor → apiBase
CI matrix per target
Size/tree-shake discipline
```

## Diagram

```text
  tokenize + tools
       │
       ▼
  model step
       │
       ▼
  parse / act / respond
```

## Do This

Study 16-01/16-02; complete 16-03 Answers. Wipe flavorFrom and rebuild.

```bash
./scripts/run-lab.sh 16-01
```

## What You Should See

dev/prod URLs; full matrix set; Answers with budgets.

## Explanation

Unknown flavor throws. Mobile always in matrix; desktop/web optional flags. Measure per target.

## Common Mistakes

prod pointing at stage; CI android-only; ignoring web size.

## Extra Credit / Hard Mode

Add staging flavor; HARD MODE 16-02.

After green: delete function/widget bodies (keep signatures + tests), wait 48h, re-implement **blind** until green again. That is the hard way.

## Checkpoint

1. prod apiBase?
2. desktop:true adds which targets?
3. Why web size budget tighter?

## Standards

**PRIMARY:** Flutter framework docs + [Flutter style guide](https://github.com/flutter/flutter/wiki/Style-Guide-for-Flutter-Repo); language floor = Dart spec.
Track catalog: [REFERENCES.md](../REFERENCES.md).
