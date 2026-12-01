# 07 — CONNECT + absolute-URI routing sketch

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable rule engines and proxy pipeline sketches. No exploit/bypass PoCs; no live nftables/iptables mutation.**

## Mental model

CONNECT + absolute-URI routing sketch.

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

- `07-01` — CONNECT method routing sketch (`lab_07_01_connect_route`)
- `07-02` — Absolute-URI forward routing (`lab_07_02_absolute_uri`)

```bash
make lab 07-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized / defensive config only)?

## Standards

- **PRIMARY:** RFC 7230 / RFC 9110 — proxy request forms
- See also track [REFERENCES.md](../REFERENCES.md)
