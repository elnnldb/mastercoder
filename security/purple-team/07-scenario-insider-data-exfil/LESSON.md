# 07 — Scenario: insider data exfil (DLP)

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

- `07-01` — DLP fixture event schema (`lab_07_01_dlp_fixture_events`)
- `07-02` — DLP detections on fixtures (`lab_07_02_exfil_detections`)

```bash
make lab 07-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized purple / defense only)?

## Standards

- **PRIMARY:** DLP / data protection; ATT&CK Exfiltration — fixtures only
- See also track [REFERENCES.md](../REFERENCES.md)
