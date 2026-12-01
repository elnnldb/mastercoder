# 02 — Evidence bag hashing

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

- `02-01` — SHA-256 bag digest (`lab_02_01_sha256_bag_digest`)
- `02-02` — Verify bag digest (`lab_02_02_verify_digest`)

```bash
make lab 02-01
# or: cargo test -p m02_evidence_bag_hash --lib
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the authorized-forensics boundary (synthetic fixtures only)?

## Standards

- **PRIMARY:** FIPS 180-4 (SHA-256); NIST SP 800-86 hashing
- See also track [REFERENCES.md](../REFERENCES.md)
