# 12 — active/standby health check gate

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable rule engines and proxy pipeline sketches. No exploit/bypass PoCs; no live nftables/iptables mutation.**

## Mental model

active/standby health check gate.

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

- `12-01` — Health-check probe result (`lab_12_01_health_check`)
- `12-02` — Active/standby failover gate (`lab_12_02_failover_gate`)

```bash
make lab 12-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized / defensive config only)?

## Standards

- **PRIMARY:** HA / failover ops practice
- See also track [REFERENCES.md](../REFERENCES.md)
