# 12 — Containment playbook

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

- `12-01` — Isolate / disable / revoke steps as data (`lab_12_01_isolate_disable_revoke`)
- `12-02` — Playbook step ordering (`lab_12_02_playbook_order`)

```bash
make lab 12-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized purple / defense only)?

## Standards

- **PRIMARY:** NIST SP 800-61 containment — isolate/disable/revoke as data
- See also track [REFERENCES.md](../REFERENCES.md)
