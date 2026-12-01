# 01 — Dependency manifest parse

**DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.**

Host-testable SCA / OSS-risk product engineering in Rust (fixtures/mocks).
Outcome: Cargo.lock / package-lock–like IR from synthetic lines.

## Mental model

Dependency manifest parse.

## Diagram

```text
  Cargo.lock lines / npm JSON lines
              |
              v
         parse lines
              |
              v
            DepIR[]
```

## Labs

- `01-01` — Cargo.lock-like parse (`lab_01_01_cargo_lock_lines`)
- `01-02` — package-lock–like parse (`lab_01_02_npm_lock_lines`)

```bash
make lab 01-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
