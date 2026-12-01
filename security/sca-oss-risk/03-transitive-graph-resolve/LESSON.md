# 03 — Transitive graph resolve

**DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.**

Host-testable SCA / OSS-risk product engineering in Rust (fixtures/mocks).
Outcome: Direct vs transitive depth.

## Mental model

Transitive graph resolve.

## Diagram

```text
  root --> A --> B
           |
           +--> C
  depth(A)=1 Direct; depth(B)=2 Transitive
```

## Labs

- `03-01` — Build dep graph (`lab_03_01_build_dep_graph`)
- `03-02` — Depth classify (`lab_03_02_depth_classify`)

```bash
make lab 03-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
