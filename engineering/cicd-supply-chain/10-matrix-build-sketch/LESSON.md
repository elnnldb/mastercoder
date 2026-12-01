# 10 — Matrix build sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable CI/CD & supply-chain policy sketches. No bypass of real signing infrastructure or production admission controllers.**

Matrix builds expand OS × arch into parallel jobs.

## Mental model

os × arch jobs

## Diagram

```text
  os[]  ×  arch[]
        │
        ▼
   jobs: linux-amd64, linux-arm64, …
        │
        ▼
   job_id = "{os}-{arch}"
```

## Labs

- `10-01` — Matrix expand (`lab_10_01_matrix_expand`)
- `10-02` — Matrix job ids (`lab_10_02_matrix_jobs`)

```bash
make lab 10-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary?

## Standards

- **PRIMARY:** CI matrix build industry practice
- See also track [REFERENCES.md](../REFERENCES.md)
