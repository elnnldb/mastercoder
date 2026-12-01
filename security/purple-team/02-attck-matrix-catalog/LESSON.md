# 02 — ATT&CK matrix catalog

**AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.**

## Mental model

Study each lab header (**WHY** / **HARD MODE**). Predict before you run.

## Diagram

```text
  technique (ATT&CK)
       │
       ├── emulate (authorized)
       └── map detections / gaps
              │
              ▼
         control improvement
```

## Labs

- `02-01` — Tactic ID → name lookup (`lab_02_01_tactic_lookup`)
- `02-02` — Technique catalog under tactics (`lab_02_02_technique_catalog`)

```bash
make lab 02-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized purple / defense only)?

## Standards

- **PRIMARY:** MITRE ATT&CK — taxonomy only
- See also track [REFERENCES.md](../REFERENCES.md)
