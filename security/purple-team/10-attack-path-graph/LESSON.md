# 10 — Attack-path graph

**AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.**

## Mental model

Study each lab header (**WHY** / **HARD MODE**). Predict before you run.

## Diagram

```text
  technique (ATT&CK)
       │
       ├── emulate (authorized)
       └── map detections / gaps
              │
              ▼
         control improvement
```

## Labs

- `10-01` — Asset nodes in path graph (`lab_10_01_asset_nodes`)
- `10-02` — Edges labeled with technique IDs (`lab_10_02_technique_edges`)

```bash
make lab 10-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized purple / defense only)?

## Standards

- **PRIMARY:** ATT&CK path mapping — nodes=assets, edges=technique IDs
- See also track [REFERENCES.md](../REFERENCES.md)
