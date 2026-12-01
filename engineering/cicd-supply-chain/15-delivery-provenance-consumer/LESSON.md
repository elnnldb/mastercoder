# 15 — Delivery provenance consumer

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable CI/CD & supply-chain policy sketches. No bypass of real signing infrastructure or production admission controllers.**

Admission verifies the full provenance chain before delivery completes.

## Mental model

admission verifies chain

## Diagram

```text
  chain: digest → attest → builder → materials
                    │
                    ▼
           complete? ──no──► DENY
                    │ yes
                    ▼
                  ALLOW
```

## Labs

- `15-01` — Chain fields (`lab_15_01_chain_fields`)
- `15-02` — Admission verifies chain (`lab_15_02_admission_verifies_chain`)

```bash
make lab 15-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary?

## Standards

- **PRIMARY:** SLSA / in-toto verification at admission
- See also track [REFERENCES.md](../REFERENCES.md)
