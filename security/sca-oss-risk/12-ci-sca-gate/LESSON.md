# 12 — CI SCA gate

**DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.**

Host-testable SCA / OSS-risk product engineering in Rust (fixtures/mocks).
Outcome: Build fails on CRITICAL / denied license.

## Mental model

CI SCA gate.

## Diagram

```text
  findings + licenses
         |
         v
  CRITICAL? or denied SPDX?
         |
         v
  CI Pass / Fail
```

## Labs

- `12-01` — Fail on CRITICAL (`lab_12_01_fail_on_critical`)
- `12-02` — Fail on denied license (`lab_12_02_fail_on_denied_license`)

```bash
make lab 12-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
