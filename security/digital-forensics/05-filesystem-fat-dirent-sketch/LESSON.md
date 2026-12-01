# 05 — FAT directory entry sketch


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

- `05-01` — FAT short name parse (`lab_05_01_fat_short_name`)
- `05-02` — FAT starting cluster (`lab_05_02_fat_cluster`)

```bash
make lab 05-01
# or: cargo test -p m05_filesystem_fat_dirent_sketch --lib
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the authorized-forensics boundary (synthetic fixtures only)?

## Standards

- **PRIMARY:** FAT filesystem concepts (short name + cluster)
- See also track [REFERENCES.md](../REFERENCES.md)
