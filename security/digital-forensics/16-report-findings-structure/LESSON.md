# 16 — Report findings structure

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

- `16-01` — Finding id + evidence refs (`lab_16_01_finding_struct`)
- `16-02` — Confidence + refs gate (`lab_16_02_confidence_refs`)

```bash
make lab 16-01
# or: cargo test -p m16_report_findings_structure --lib
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the authorized-forensics boundary (synthetic fixtures only)?

## Standards

- **PRIMARY:** NIST SP 800-86 / 800-61 reporting
- See also track [REFERENCES.md](../REFERENCES.md)
