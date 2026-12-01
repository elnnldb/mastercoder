# 00 — CI/CD mindset

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable CI/CD & supply-chain policy sketches. No bypass of real signing infrastructure or production admission controllers.**

Pipeline-as-code and fail-closed gates are the foundation of trustworthy delivery. Click-ops pipelines drift; unknown gate results must block.

## Mental model

pipeline as code; fail-closed gates

## Diagram

```text
  engineer ──► pipeline.yml (reviewed)
                    │
                    ▼
              ┌─────────────┐
              │ stage graph │
              └──────┬──────┘
                     ▼
           gate? ──Pass──► next
             │
           Fail/Unknown
             │
             ▼
           BLOCK (fail closed)
```

## Labs

- `00-01` — Pipeline as code (`lab_00_01_pipeline_as_code`)
- `00-02` — Fail-closed gates (`lab_00_02_fail_closed_gates`)

```bash
make lab 00-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary?

## Standards

- **PRIMARY:** NIST SSDF — pipeline/process integrity mindset
- See also track [REFERENCES.md](../REFERENCES.md)
