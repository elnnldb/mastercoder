# 03 — Disk image format sketches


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

- `03-01` — Raw image header fields (`lab_03_01_raw_image_header`)
- `03-02` — E01-like header fields (`lab_03_02_e01_header_fields`)

```bash
make lab 03-01
# or: cargo test -p m03_disk_image_formats_sketch --lib
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the authorized-forensics boundary (synthetic fixtures only)?

## Standards

- **PRIMARY:** NIST SP 800-86 imaging models; industry E01 header fields
- See also track [REFERENCES.md](../REFERENCES.md)
