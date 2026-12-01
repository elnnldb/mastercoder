# 14 — Adaptive multiplatform

One codebase is not one UX. Width and platform both matter.

## Mental model

```
Breakpoints by width
Material vs Cupertino
Desktop Shortcuts/Actions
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

Study 14-01…14-03. Pump widths; Cupertino vs Elevated; meta+N.

```bash
./scripts/run-lab.sh 14-01
```

## What You Should See

bottomBar/rail/drawer texts; kit widgets; news: 1.

## Explanation

LayoutBuilder not Platform for chrome. forceMaterial escape hatch. Focus autofocus for shortcuts.

## Common Mistakes

Platform for breakpoints; no menu on desktop; Shortcuts without Focus.

## Extra Credit / Hard Mode

Add linux menuBarExpected case study; HARD MODE 14-03.

After green: delete function/widget bodies (keep signatures + tests), wait 48h, re-implement **blind** until green again. That is the hard way.

## Checkpoint

1. 390 width → which NavForm?
2. When Cupertino on Android?
3. Why autofocus Focus?

## Standards

**PRIMARY:** Flutter framework docs + [Flutter style guide](https://github.com/flutter/flutter/wiki/Style-Guide-for-Flutter-Repo); language floor = Dart spec.
Track catalog: [REFERENCES.md](../REFERENCES.md).
