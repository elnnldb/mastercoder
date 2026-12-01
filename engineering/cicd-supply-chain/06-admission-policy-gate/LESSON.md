# 06 — Admission policy gate

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable CI/CD & supply-chain policy sketches. No bypass of real signing infrastructure or production admission controllers.**

Cluster/admission deploy paths must refuse unattested artifacts.

## Mental model

deploy blocked without attest

## Diagram

```text
  deploy request
        ├─ image digest
        └─ attestation?
              │ missing
              ▼
           DENY / blocked
              │ present
              ▼
            ALLOW
```

## Labs

- `06-01` — Require attestation (`lab_06_01_require_attestation`)
- `06-02` — Deploy blocked without attest (`lab_06_02_deploy_blocked`)

```bash
make lab 06-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary?

## Standards

- **PRIMARY:** Admission control / policy gate industry practice; SLSA verify
- See also track [REFERENCES.md](../REFERENCES.md)
