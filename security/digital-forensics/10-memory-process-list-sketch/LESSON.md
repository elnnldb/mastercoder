# 10 — Memory process list sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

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

- `10-01` — EPROCESS-like row (`lab_10_01_eprocess_row`)
- `10-02` — Process name/pid/ppid table (`lab_10_02_process_table`)

```bash
make lab 10-01
# or: cargo test -p m10_memory_process_list_sketch --lib
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the authorized-forensics boundary (synthetic fixtures only)?

## Standards

- **PRIMARY:** Volatility / EPROCESS-like structures — teaching fixtures
- See also track [REFERENCES.md](../REFERENCES.md)
