# 04 — Async UI

Future created in build = spinner storm. Timer without cancel = dispose crash.

## Mental model

```
Store Future in State once
StreamBuilder owns subscription UI
Cancel timers/subs in dispose
```

## Diagram

```text
  producer ──► log / queue ──► consumers
                  │
                  ├── at-most / at-least / exactly-once sketch
                  └── retention / offset commit
```

## Do This

Study 04-01…04-03. Prove createCount stays 1; stream ticks; timer cancels.

```bash
./scripts/run-lab.sh 04-01
```

## What You Should See

Stable future; Text 1 then 2; dispose without error.

## Explanation

FutureBuilder needs a stable future reference. StreamBuilder rebuilds on events. Cancel in dispose before super.

## Common Mistakes

loader() in build; ignoring ConnectionState; forgetting timer.cancel.

## Extra Credit / Hard Mode

Add mounted check inside timer; HARD MODE 04-01 blind.

After green: delete function/widget bodies (keep signatures + tests), wait 48h, re-implement **blind** until green again. That is the hard way.

## Checkpoint

1. Why is future: fetch() in build wrong?
2. Who cancels StreamBuilder?
3. What leaks if Timer is not cancelled?

## Standards

**PRIMARY:** Flutter framework docs + [Flutter style guide](https://github.com/flutter/flutter/wiki/Style-Guide-for-Flutter-Repo); language floor = Dart spec.
Track catalog: [REFERENCES.md](../REFERENCES.md).
