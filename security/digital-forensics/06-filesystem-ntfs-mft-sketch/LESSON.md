# 06 — NTFS MFT record sketch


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

- `06-01` — FILE record magic (`lab_06_01_mft_file_record`)
- `06-02` — MFT header fields (`lab_06_02_mft_header_fields`)

```bash
make lab 06-01
# or: cargo test -p m06_filesystem_ntfs_mft_sketch --lib
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the authorized-forensics boundary (synthetic fixtures only)?

## Standards

- **PRIMARY:** NTFS FILE record header concepts
- See also track [REFERENCES.md](../REFERENCES.md)
