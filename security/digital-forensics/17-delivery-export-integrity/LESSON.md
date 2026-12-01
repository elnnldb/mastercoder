# 17 — Delivery export integrity

**AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.**

## Mental model

Study each lab header (**WHY** / **HARD MODE**). Predict before you run.

## Diagram

```text
  message ──► H ──► digest
                 │
                 └── integrity / fingerprint (not encryption)
```

## Labs

- `17-01` — Export package hash manifest (`lab_17_01_hash_manifest`)
- `17-02` — Seal gate (`lab_17_02_seal_gate`)

```bash
make lab 17-01
# or: cargo test -p m17_delivery_export_integrity --lib
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the authorized-forensics boundary (synthetic fixtures only)?

## Standards

- **PRIMARY:** ISO/IEC 27037; hash manifests / seal
- See also track [REFERENCES.md](../REFERENCES.md)
