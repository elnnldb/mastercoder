# 13 — Browser artifact catalog

**AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.**

## Mental model

Study each lab header (**WHY** / **HARD MODE**). Predict before you run.

## Diagram

```text
  acquire image
       │
       ▼
  verify hash
       │
       ▼
  parse / carve / timeline
```

## Labs

- `13-01` — History/download/cookie records (`lab_13_01_browser_records`)
- `13-02` — Query artifact catalog (`lab_13_02_artifact_query`)

```bash
make lab 13-01
# or: cargo test -p m13_browser_artifact_catalog --lib
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the authorized-forensics boundary (synthetic fixtures only)?

## Standards

- **PRIMARY:** Browser history/download/cookie record catalogs — industry
- See also track [REFERENCES.md](../REFERENCES.md)
