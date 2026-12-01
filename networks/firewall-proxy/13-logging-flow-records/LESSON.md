# 13 — normalize deny/allow events

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable rule engines and proxy pipeline sketches. No exploit/bypass PoCs; no live nftables/iptables mutation.**

## Mental model

normalize deny/allow events.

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

- `13-01` — Deny/allow flow event schema (`lab_13_01_flow_event`)
- `13-02` — Normalize flow log records (`lab_13_02_normalize_log`)

```bash
make lab 13-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized / defensive config only)?

## Standards

- **PRIMARY:** Flow logging / SIEM normalize practice
- See also track [REFERENCES.md](../REFERENCES.md)
