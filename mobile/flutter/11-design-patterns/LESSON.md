# 11 — Design patterns

Repository, platform adapter, command undo — patterns that earn their keep.

## Mental model

```
Repo hides storage
Adapter per platform
Command = execute/undo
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

Study 11-01…11-03. InMemory notes; io/web paths; append undo.

```bash
./scripts/run-lab.sh 11-01
```

## What You Should See

list ['a']; /tmp vs /web_tmp; Hi! → undo → Hi.

## Explanation

Swap repos in tests. selectAdapter avoids dart:io on web. Bus keeps history.

## Common Mistakes

UI talking to SQLite; Platform.isX in domain; undo without history stack.

## Extra Credit / Hard Mode

Redo command; HARD MODE 11-03.

After green: delete function/widget bodies (keep signatures + tests), wait 48h, re-implement **blind** until green again. That is the hard way.

## Checkpoint

1. What does repository own?
2. Why PathProviderPort?
3. How does undo know chunk length?

## Standards

**PRIMARY:** Flutter framework docs + [Flutter style guide](https://github.com/flutter/flutter/wiki/Style-Guide-for-Flutter-Repo); language floor = Dart spec.
Track catalog: [REFERENCES.md](../REFERENCES.md).
