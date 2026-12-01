# 14 — Safe RE scope

Safe RE scope.

## Diagram

```text
  engagement request
       │
       ▼
  written authorization + scope / RoE
       │
       ├── in-scope  → proceed (logging / evidence)
       └── out-of-scope → STOP
```

## Labs

- `14-01` — RE scope policy
- `14-02` — Redact secrets

```bash
make lab ID=14-01
```

## Checkpoint

1. What may you RE?
2. Why redact dumps?

## Standards

- **PRIMARY:** Industry practice + authorization/policy (safe RE scope)
- See also track [REFERENCES.md](../REFERENCES.md)
