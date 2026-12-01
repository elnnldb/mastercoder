# 09 — SBOM CycloneDX minimal

**DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.**

Host-testable SCA / OSS-risk product engineering in Rust (fixtures/mocks).
Outcome: components[] emit/parse.

## Mental model

SBOM CycloneDX minimal.

## Diagram

```text
  DepIR[] --> emit components[]
       |
       +--> parse components[] --> fields
```

## Labs

- `09-01` — Emit components[] (`lab_09_01_emit_components`)
- `09-02` — Parse components[] (`lab_09_02_parse_components`)

```bash
make lab 09-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
