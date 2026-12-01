# 18 — Plugin & package delivery

Federated layout + platform interface + pub hygiene are the product.

## Mental model

```
app + platform_interface + per-OS
invoke behind interface
pub.dev checklist
```

## Diagram

```text
  request (method + path + headers)
       │
       ▼
  route table (priority / specificity)
       │
       ▼
  plugin chain → upstream
```

## Do This

Study 18-01/18-02; complete 18-03 Answers. Recite federated package names blind.

```bash
./scripts/run-lab.sh 18-01
```

## What You Should See

battery_* list; level()→77; Answers filled.

## Explanation

Federated splits ownership. Interface hides MethodChannel. Semver careful on interface changes.

## Common Mistakes

Monolith plugin forever; binding app to channel strings; publish_to none on public plugins.

## Extra Credit / Hard Mode

Add macos package name; HARD MODE 18-01.

After green: delete function/widget bodies (keep signatures + tests), wait 48h, re-implement **blind** until green again. That is the hard way.

## Checkpoint

1. Which packages publish?
2. Method name for level?
3. Optional interface param → which semver?

## Standards

**PRIMARY:** Flutter framework docs + [Flutter style guide](https://github.com/flutter/flutter/wiki/Style-Guide-for-Flutter-Repo); language floor = Dart spec.
Track catalog: [REFERENCES.md](../REFERENCES.md).
