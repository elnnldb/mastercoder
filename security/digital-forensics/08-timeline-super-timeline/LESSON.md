# 08 — Super-timeline / MACB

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

- `08-01` — Normalize MACB timestamps (`lab_08_01_normalize_macb`)
- `08-02` — Sort timeline events (`lab_08_02_sort_events`)

```bash
make lab 08-01
# or: cargo test -p m08_timeline_super_timeline --lib
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the authorized-forensics boundary (synthetic fixtures only)?

## Standards

- **PRIMARY:** NIST SP 800-86 timeline analysis
- See also track [REFERENCES.md](../REFERENCES.md)
