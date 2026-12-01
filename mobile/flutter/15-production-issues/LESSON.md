# 15 — Production issues

Stale async, partial sync, retry storms, leaks — the pager set.

## Mental model

```
mounted gates
Per-item results
Retry budget
Leak track/untrack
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

Study 15-01…15-04. Ignore after dispose; partial ok/fail; 100/200/400/null; leaks list.

```bash
./scripts/run-lab.sh 15-01
```

## What You Should See

All production labs green.

## Explanation

Never setState if !mounted. Catch per item. Cap exponential backoff. Assert no leftover ids.

## Common Mistakes

All-or-nothing sync; infinite retry; forgetting untrack.

## Extra Credit / Hard Mode

Add jitter test; HARD MODE 15-01+15-03.

After green: delete function/widget bodies (keep signatures + tests), wait 48h, re-implement **blind** until green again. That is the hard way.

## Checkpoint

1. What does 15-01 ignore?
2. Why per-item results?
3. When does nextDelayMs return null?

## Standards

**PRIMARY:** Flutter framework docs + [Flutter style guide](https://github.com/flutter/flutter/wiki/Style-Guide-for-Flutter-Repo); language floor = Dart spec.
Track catalog: [REFERENCES.md](../REFERENCES.md).
