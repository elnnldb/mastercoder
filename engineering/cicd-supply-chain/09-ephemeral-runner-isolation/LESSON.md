# 09 — Ephemeral runner isolation

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable CI/CD & supply-chain policy sketches. No bypass of real signing infrastructure or production admission controllers.**

Dirty workspaces leak state across jobs; wipe gates enforce ephemeral isolation.

## Mental model

workspace wipe gate

## Diagram

```text
  runner start
        │
        ▼
   workspace dirty?
        │ yes → BLOCK
        │ wipe
        ▼
      READY
```

## Labs

- `09-01` — Workspace dirty detect (`lab_09_01_workspace_dirty`)
- `09-02` — Wipe gate (`lab_09_02_wipe_gate`)

```bash
make lab 09-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary?

## Standards

- **PRIMARY:** Ephemeral CI runner isolation practice
- See also track [REFERENCES.md](../REFERENCES.md)
