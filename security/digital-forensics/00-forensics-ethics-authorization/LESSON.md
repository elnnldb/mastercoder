# 00 — Forensics ethics & authorization

**AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.**

## Mental model

Study each lab header (**WHY** / **HARD MODE**). Predict before you run.

## Diagram

```text
  engagement request
       │
       ▼
  written authorization + scope / RoE
       │
       ├── in-scope  → proceed (logging / evidence)
       └── out-of-scope → STOP
```

## Labs

- `00-01` — Legal authority gate (`lab_00_01_legal_authority_gate`)
- `00-02` — RoE / scope fail-closed gate (`lab_00_02_roe_scope_gate`)

```bash
make lab 00-01
# or: cargo test -p m00_forensics_ethics_authorization --lib
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the authorized-forensics boundary (synthetic fixtures only)?

## Standards

- **PRIMARY:** NIST SP 800-86 / ISO/IEC 27037 / legal authority
- See also track [REFERENCES.md](../REFERENCES.md)
