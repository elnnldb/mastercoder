# 05 — License policy deny/allow

**DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.**

Host-testable SCA / OSS-risk product engineering in Rust (fixtures/mocks).
Outcome: GPL vs Apache conflict / deny list.

## Mental model

License policy deny/allow.

## Diagram

```text
  SPDX id --> deny list? --> Deny
       |
       +--> pair conflict? --> Conflict / OK
```

## Labs

- `05-01` — Deny-list check (`lab_05_01_deny_list_check`)
- `05-02` — GPL vs Apache conflict (`lab_05_02_gpl_apache_conflict`)

```bash
make lab 05-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
