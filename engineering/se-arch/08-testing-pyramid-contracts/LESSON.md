# 08 — Testing pyramid & contracts

## Mental model

```
Architecture is reversible decisions + feedback loops, not framework fashion.
```

## Rules that matter

1. Write acceptance criteria before code.
2. Boundaries beat cleverness; measure coupling.
3. Production feedback (SLOs, incidents) closes the loop.

## Diagram

```text
  requirement / problem
       │
       ▼
  ADR (context → decision → consequences)
       │
       ▼
  module boundaries + quality gates
```

## Labs

- `08-01 Contract schema`
- `08-02 Pyramid counts`

```bash
make lab 08
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What decision does this module force you to make explicit?
2. What fails in production if you skip the boundary?
3. How would you teach this lab in five minutes?

## Standards

- Primary: ISTQB (light) / consumer-driven contracts
- Full map: [REFERENCES.md](../REFERENCES.md)
