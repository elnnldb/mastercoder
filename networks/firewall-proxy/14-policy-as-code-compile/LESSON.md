# 14 — YAML-like IR → rule table

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable rule engines and proxy pipeline sketches. No exploit/bypass PoCs; no live nftables/iptables mutation.**

## Mental model

YAML-like IR → rule table.

## Diagram

```text
  Principal / Subject
       │  credentials / assertion
       ▼
  Identity provider ──► token / session
       │
       ▼
  Policy engine (RBAC / ABAC)
       │ allow / deny
       ▼
  Resource
```

## Labs

- `14-01` — Parse YAML-like policy IR lines (`lab_14_01_yaml_ir_parse`)
- `14-02` — Compile IR into rule table (`lab_14_02_compile_rules`)

```bash
make lab 14-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized / defensive config only)?

## Standards

- **PRIMARY:** Policy-as-code / change IR practice
- See also track [REFERENCES.md](../REFERENCES.md)
