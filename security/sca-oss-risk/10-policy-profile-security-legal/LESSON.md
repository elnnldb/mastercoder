# 10 — Policy profile security+legal

**DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.**

Host-testable SCA / OSS-risk product engineering in Rust (fixtures/mocks).
Outcome: Security gate + legal gate AND.

## Mental model

Policy profile security+legal.

## Diagram

```text
  security_ok --+
                +-- AND --> Allow / Deny
  legal_ok ------+
```

## Labs

- `10-01` — Security gate (`lab_10_01_security_gate`)
- `10-02` — Security AND legal (`lab_10_02_combined_and_gate`)

```bash
make lab 10-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
