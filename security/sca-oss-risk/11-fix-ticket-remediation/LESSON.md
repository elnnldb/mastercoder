# 11 — Fix ticket remediation

**DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.**

Host-testable SCA / OSS-risk product engineering in Rust (fixtures/mocks).
Outcome: Finding → upgrade advice version sketch.

## Mental model

Fix ticket remediation.

## Diagram

```text
  finding (CVE, pkg, ver)
         |
         v
  ticket fields
         |
         v
  upgrade advice version
```

## Labs

- `11-01` — Finding → ticket (`lab_11_01_finding_to_ticket`)
- `11-02` — Upgrade advice (`lab_11_02_upgrade_advice`)

```bash
make lab 11-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
