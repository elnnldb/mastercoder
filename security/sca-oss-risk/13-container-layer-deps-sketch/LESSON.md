# 13 — Container layer deps sketch

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production scanners, binary match engines, or ASPM platforms.

**DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.**

Host-testable SCA / OSS-risk product engineering in Rust (fixtures/mocks).
Outcome: Image layer → package list IR.

## Mental model

Container layer deps sketch.

## Diagram

```text
  layer0 pkgs
  layer1 pkgs  --> merge/dedupe --> inventory IR
  layerN pkgs
```

## Labs

- `13-01` — Layer → packages (`lab_13_01_layer_packages`)
- `13-02` — Merge layer inventory (`lab_13_02_merge_layer_inventory`)

```bash
make lab 13-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
