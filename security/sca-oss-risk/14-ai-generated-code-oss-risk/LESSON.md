# 14 — AI-generated code OSS risk

**DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.**

Host-testable SCA / OSS-risk product engineering in Rust (fixtures/mocks).
Outcome: AI-assisted file → SCA scan required; link ip-ai-protection.

## Mental model

AI-generated code OSS risk.

## Diagram

```text
  file metadata (ai_assisted?)
         |
         v
  flag AI-assisted
         |
         v
  SCA scan required before merge
```

## Labs

- `14-01` — AI-assisted file flag (`lab_14_01_ai_assisted_flag`)
- `14-02` — SCA scan required (`lab_14_02_sca_scan_required`)

```bash
make lab 14-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
