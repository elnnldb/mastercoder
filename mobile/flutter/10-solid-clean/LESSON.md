# 10 — SOLID & clean architecture

Ports invert dependencies. Domain never imports UI.

## Mental model

```
Port + adapter
Layer DAG
Locator at main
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

Study 10-01…10-03. Greeter via MemoryUserAdapter; import rules; Locator.

```bash
./scripts/run-lab.sh 10-01
```

## What You Should See

Hello Ada; allowedImport matrix; get<String>() works.

## Explanation

Domain depends on abstractions. ui/data → domain only. Composition root = main.

## Common Mistakes

domain→data; new Http in widgets; service locator everywhere (prefer constructor inject).

## Extra Credit / Hard Mode

Add failing adapter test; HARD MODE 10-02.

After green: delete function/widget bodies (keep signatures + tests), wait 48h, re-implement **blind** until green again. That is the hard way.

## Checkpoint

1. What is a port?
2. Why can't domain import ui?
3. Where is the composition root?

## Standards

**PRIMARY:** Flutter framework docs + [Flutter style guide](https://github.com/flutter/flutter/wiki/Style-Guide-for-Flutter-Repo); language floor = Dart spec.
Track catalog: [REFERENCES.md](../REFERENCES.md).
