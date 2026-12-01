# 08 — Scenario: cloud token theft hygiene

**AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.**

## Mental model

Hygiene checks only. Never IMDS abuse or token-stealing recipes.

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

- `08-01` — IMDSv2 hygiene checks (`lab_08_01_imdsv2_hygiene`)
- `08-02` — Token lifetime / scope hygiene (`lab_08_02_token_checks`)

```bash
make lab 08-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized purple / defense only)?

## Standards

- **PRIMARY:** Cloud IMDS / token hygiene (industry) — no theft how-to
- See also track [REFERENCES.md](../REFERENCES.md)
