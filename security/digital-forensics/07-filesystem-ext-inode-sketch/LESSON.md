# 07 — ext inode sketch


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

- `07-01` — Inode mode / size (`lab_07_01_inode_mode_size`)
- `07-02` — Inode block pointers (`lab_07_02_inode_blocks`)

```bash
make lab 07-01
# or: cargo test -p m07_filesystem_ext_inode_sketch --lib
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the authorized-forensics boundary (synthetic fixtures only)?

## Standards

- **PRIMARY:** ext filesystem inode concepts
- See also track [REFERENCES.md](../REFERENCES.md)
