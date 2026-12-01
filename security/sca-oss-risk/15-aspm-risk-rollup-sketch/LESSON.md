# 15 — ASPM risk rollup sketch

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production scanners, binary match engines, or ASPM platforms.

**DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.**

Host-testable SCA / OSS-risk product engineering in Rust (fixtures/mocks).
Outcome: App → findings count by severity posture.

## Mental model

ASPM risk rollup sketch.

## Diagram

```text
  app findings[]
         |
         v
  count by severity
         |
         v
  RiskPosture
```

## Labs

- `15-01` — Severity counts (`lab_15_01_severity_counts`)
- `15-02` — App posture (`lab_15_02_app_posture`)

```bash
make lab 15-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
