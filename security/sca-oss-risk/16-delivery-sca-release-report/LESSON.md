# 16 — Delivery SCA release report

**DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.**

Host-testable SCA / OSS-risk product engineering in Rust (fixtures/mocks).
Outcome: Executive counts + blocked components list.

## Mental model

Delivery SCA release report.

## Diagram

```text
  scan results
         |
         v
  executive counts
         |
         v
  blocked components[]
```

## Labs

- `16-01` — Executive counts (`lab_16_01_executive_counts`)
- `16-02` — Blocked components list (`lab_16_02_blocked_components`)

```bash
make lab 16-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
