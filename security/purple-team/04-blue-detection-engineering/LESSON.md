# 04 — Blue detection engineering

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

- `04-01` — Parse synthetic telemetry lines (`lab_04_01_synthetic_log_parse`)
- `04-02` — Detection rule on synthetic events (`lab_04_02_detection_rule`)

```bash
make lab 04-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized purple / defense only)?

## Standards

- **PRIMARY:** Detection engineering practice; Sigma-like fields — synthetic only
- See also track [REFERENCES.md](../REFERENCES.md)
