# 11 — Purple loop: inject → detect

**AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.**

## Mental model

Inject synthetic fixtures; detectors fire; then IR. No real attacks.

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

- `11-01` — Synthetic attack fixture injector (`lab_11_01_fixture_injector`)
- `11-02` — Detector fires on injected fixture (`lab_11_02_detector_fire`)

```bash
make lab 11-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized purple / defense only)?

## Standards

- **PRIMARY:** Purple-team practice — fixture inject → detect
- See also track [REFERENCES.md](../REFERENCES.md)
