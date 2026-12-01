# 07 — CVSS severity rollups

**DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.**

Host-testable SCA / OSS-risk product engineering in Rust (fixtures/mocks).
Outcome: Component → max severity.

## Mental model

CVSS severity rollups.

## Diagram

```text
  CVSS score --> severity band
  findings[] --> max(band) per component
```

## Labs

- `07-01` — Score → severity (`lab_07_01_score_to_severity`)
- `07-02` — Component max severity (`lab_07_02_component_max`)

```bash
make lab 07-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
