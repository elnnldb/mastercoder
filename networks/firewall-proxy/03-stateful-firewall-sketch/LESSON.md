# 03 — NEW/ESTABLISHED/RELATED table


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable rule engines and proxy pipeline sketches. No exploit/bypass PoCs; no live nftables/iptables mutation.**

## Mental model

NEW/ESTABLISHED/RELATED table.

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

- `03-01` — Conntrack state enum + transitions (`lab_03_01_conntrack_states`)
- `03-02` — Stateful table lookup / insert (`lab_03_02_stateful_table`)

```bash
make lab 03-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized / defensive config only)?

## Standards

- **PRIMARY:** RFC 793 — TCP state; conntrack mental model
- See also track [REFERENCES.md](../REFERENCES.md)
