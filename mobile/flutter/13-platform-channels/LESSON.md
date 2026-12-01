# 13 — Platform channels & FFI

Unknown methods, bad codecs, use-after-free — bridges fail loudly or worse.

## Mental model

```
MethodChannel handlers
EventChannel cancel
FFI free tracking
```

## Diagram

```text
  MAJOR.MINOR.PATCH
       │
       ├── MAJOR: breaking
       ├── MINOR: additive compat
       └── PATCH: fix compat

  public surface ⊆ semver contract
```

## Do This

Study 13-01…13-03. sum invoke; cancel flag; safestrlen after free throws.

```bash
./scripts/run-lab.sh 13-01
```

## What You Should See

5 from sum; cancelled true; StateError after free.

## Explanation

Missing method → Exception. Cancel stops native work. Freed handles must refuse ops.

## Common Mistakes

Passing DateTime over standard codec; ignoring cancel; use-after-free.

## Extra Credit / Hard Mode

Add codec list/map cases; HARD MODE 13-03.

After green: delete function/widget bodies (keep signatures + tests), wait 48h, re-implement **blind** until green again. That is the hard way.

## Checkpoint

1. What types are standard codec?
2. Why onCancel?
3. What does freed guard prevent?

## Standards

**PRIMARY:** Flutter framework docs + [Flutter style guide](https://github.com/flutter/flutter/wiki/Style-Guide-for-Flutter-Repo); language floor = Dart spec.
Track catalog: [REFERENCES.md](../REFERENCES.md).
