# 06 — Scenario: ransomware-like stages + IR

**AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.**

## Mental model

Stage labels + backups/IR. Never ransomware source or encryptors.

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

- `06-01` — Ransomware-like stage model (no malware) (`lab_06_01_stage_model`)
- `06-02` — Backup / IR readiness gates (`lab_06_02_backup_ir_gates`)

```bash
make lab 06-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized purple / defense only)?

## Standards

- **PRIMARY:** NIST SP 800-61; backup/IR practice — no ransomware code
- See also track [REFERENCES.md](../REFERENCES.md)
