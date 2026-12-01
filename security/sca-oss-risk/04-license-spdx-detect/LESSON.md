# 04 — License SPDX detect

**DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.**

Host-testable SCA / OSS-risk product engineering in Rust (fixtures/mocks).
Outcome: Declared license → SPDX id.

## Mental model

License SPDX detect.

## Diagram

```text
  declared string
        |
        v
   map -> SPDX id
        |
        v
  unknown -> NOASSERTION
```

## Labs

- `04-01` — Declared → SPDX (`lab_04_01_declared_to_spdx`)
- `04-02` — NOASSERTION / unknown (`lab_04_02_noassertion_unknown`)

```bash
make lab 04-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
