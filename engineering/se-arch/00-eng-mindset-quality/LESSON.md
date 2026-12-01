# 00 — Engineering mindset & quality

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
  requirements / ADR
       │
       ▼
  module boundaries
       │
       ▼
  quality gates
```

## Labs

- `00-01 Definition of Done`
- `00-02 Quality gates checklist`

```bash
make lab 00
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What decision does this module force you to make explicit?
2. What fails in production if you skip the boundary?
3. How would you teach this lab in five minutes?

## Standards

- Primary: ISO/IEC/IEEE 12207 / ISO/IEC 25010
- Full map: [REFERENCES.md](../REFERENCES.md)
