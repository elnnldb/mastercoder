# 15 — change window + rollback gate

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable rule engines and proxy pipeline sketches. No exploit/bypass PoCs; no live nftables/iptables mutation.**

## Mental model

change window + rollback gate.

## Diagram

```text
  packet (5-tuple)
       │
       ▼
  ordered rules ── match? ──yes──► action (allow/deny/log)
       │ no
       ▼
  next rule … → default deny
```

## Labs

- `15-01` — Change window gate (`lab_15_01_change_window`)
- `15-02` — Rollback approval gate (`lab_15_02_rollback_gate`)

```bash
make lab 15-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized / defensive config only)?

## Standards

- **PRIMARY:** Change control / rollback ops practice
- See also track [REFERENCES.md](../REFERENCES.md)
