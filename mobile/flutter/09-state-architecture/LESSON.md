# 09 — State architecture

Controllers + slices + sealed states beat bool soup.

## Mental model

```
Controller notifies
Slice listeners
Sealed AuthState transitions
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

Study 09-01…09-03 pure Dart. Run dart test. HARD MODE wipe transitions.

```bash
./scripts/run-lab.sh 09-01
```

## What You Should See

Listener fires once; cart slice only; restore_ok:u1 authenticates.

## Explanation

Widgets do not call I/O. whoRebuilds filters by slice. Illegal states unrepresentable.

## Common Mistakes

widgetShouldCallIoDirectly true; global rebuild; wildcard transitions hiding bugs.

## Extra Credit / Hard Mode

Add AuthError state; HARD MODE 09-03.

After green: delete function/widget bodies (keep signatures + tests), wait 48h, re-implement **blind** until green again. That is the hard way.

## Checkpoint

1. Why controllers?
2. What is a slice?
3. Why sealed AuthState?

## Standards

**PRIMARY:** Flutter framework docs + [Flutter style guide](https://github.com/flutter/flutter/wiki/Style-Guide-for-Flutter-Repo); language floor = Dart spec.
Track catalog: [REFERENCES.md](../REFERENCES.md).
