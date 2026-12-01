# 02 — Artifact hash & attestation

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable CI/CD & supply-chain policy sketches. No bypass of real signing infrastructure or production admission controllers.**

Content digests address artifacts immutably; attestation envelopes bind subject digest to predicate and builder.

## Mental model

sha256 + attestation envelope fields

## Diagram

```text
  artifact bytes ──► digest (sha256 shape)
                           │
                           ▼
                    attestation envelope
                    ├─ subject_digest
                    ├─ predicate_type
                    └─ builder_id
```

## Labs

- `02-01` — SHA-256 digest shape (`lab_02_01_sha256_digest`)
- `02-02` — Attestation envelope fields (`lab_02_02_attestation_envelope`)

```bash
make lab 02-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary?

## Standards

- **PRIMARY:** in-toto attestation envelope concepts; content-addressing
- See also track [REFERENCES.md](../REFERENCES.md)
