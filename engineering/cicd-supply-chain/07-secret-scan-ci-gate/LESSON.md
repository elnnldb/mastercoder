# 07 — Secret scan CI gate

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable CI/CD & supply-chain policy sketches. No bypass of real signing infrastructure or production admission controllers.**

CI must deny on high-signal secret patterns before artifacts ship.

## Mental model

pattern deny

## Diagram

```text
  workspace text
        │
        ▼
   pattern scan (AKIA / KEY / tokens)
        │ hit
        ▼
      DENY gate
        │ clean
        ▼
       PASS
```

## Labs

- `07-01` — Secret pattern detect (`lab_07_01_secret_pattern`)
- `07-02` — Secret deny gate (`lab_07_02_secret_deny_gate`)

```bash
make lab 07-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary?

## Standards

- **PRIMARY:** NIST SSDF — secret protection in CI; gitleaks-like pattern practice
- See also track [REFERENCES.md](../REFERENCES.md)
