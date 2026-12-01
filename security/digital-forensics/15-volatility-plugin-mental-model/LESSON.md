# 15 — Volatility plugin mental model

**AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.**

## Mental model

Study each lab header (**WHY** / **HARD MODE**). Predict before you run.

## Diagram

```text
  request (method + path + headers)
       │
       ▼
  route table (priority / specificity)
       │
       ▼
  plugin chain → upstream
```

## Labs

- `15-01` — Plugin name catalog (`lab_15_01_plugin_catalog`)
- `15-02` — Plugin → artifact kind map (`lab_15_02_artifact_kind_map`)

```bash
make lab 15-01
# or: cargo test -p m15_volatility_plugin_mental_model --lib
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the authorized-forensics boundary (synthetic fixtures only)?

## Standards

- **PRIMARY:** Volatility framework concepts (industry) — plugin → artifact kind
- See also track [REFERENCES.md](../REFERENCES.md)
