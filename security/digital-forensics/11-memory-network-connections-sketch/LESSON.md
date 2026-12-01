# 11 — Memory network connections sketch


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

- `11-01` — Connection row struct (`lab_11_01_conn_row`)
- `11-02` — Query connection table (`lab_11_02_conn_table_query`)

```bash
make lab 11-01
# or: cargo test -p m11_memory_network_connections_sketch --lib
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the authorized-forensics boundary (synthetic fixtures only)?

## Standards

- **PRIMARY:** Memory artifact structures — local/remote addr:port
- See also track [REFERENCES.md](../REFERENCES.md)
