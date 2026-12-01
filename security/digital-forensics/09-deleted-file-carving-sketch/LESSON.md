# 09 — Deleted-file carving sketch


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

- `09-01` — Header magic → start (`lab_09_01_header_magic_bound`)
- `09-02` — Footer bound + size cap (`lab_09_02_footer_size_cap`)

```bash
make lab 09-01
# or: cargo test -p m09_deleted_file_carving_sketch --lib
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the authorized-forensics boundary (synthetic fixtures only)?

## Standards

- **PRIMARY:** NIST SP 800-86 carving concepts — magic/footer bounds
- See also track [REFERENCES.md](../REFERENCES.md)
