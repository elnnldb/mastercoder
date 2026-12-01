# 02 — PURL package identity

**DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.**

Host-testable SCA / OSS-risk product engineering in Rust (fixtures/mocks).
Outcome: pkg:cargo/… / pkg:npm/… normalize.

## Mental model

PURL package identity.

## Diagram

```text
  ecosystem + name + version
              |
              v
         build purl
              |
              v
        normalize
              |
              v
     pkg:type/name@version
```

## Labs

- `02-01` — Build PURL (`lab_02_01_build_purl`)
- `02-02` — Normalize PURL (`lab_02_02_normalize_purl`)

```bash
make lab 02-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
