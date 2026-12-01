# 14 — Metrics: MTTDetect / MTTContain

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

- `14-01` — Mean time to detect (`lab_14_01_mtt_detect`)
- `14-02` — Mean time to contain (`lab_14_02_mtt_contain`)

```bash
make lab 14-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized purple / defense only)?

## Standards

- **PRIMARY:** NIST CSF; SOC metrics practice
- See also track [REFERENCES.md](../REFERENCES.md)
