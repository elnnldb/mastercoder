# 01 — Chain of custody

**AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.**

## Mental model

Study each lab header (**WHY** / **HARD MODE**). Predict before you run.

## Labs

- `01-01` — Append-only custody log (`lab_01_01_custody_log_append`)
- `01-02` — Custody transfer gate (`lab_01_02_transfer_gate`)

```bash
make lab 01-01
# or: cargo test -p m01_chain_of_custody --lib
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the authorized-forensics boundary (synthetic fixtures only)?

## Standards

- **PRIMARY:** ISO/IEC 27037; ACPO Good Practice — custody
- See also track [REFERENCES.md](../REFERENCES.md)
