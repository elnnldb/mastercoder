# 04 — rewrite tables


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable rule engines and proxy pipeline sketches. No exploit/bypass PoCs; no live nftables/iptables mutation.**

## Mental model

rewrite tables.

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

- `04-01` — SNAT source rewrite table (`lab_04_01_snat_rewrite`)
- `04-02` — DNAT destination rewrite table (`lab_04_02_dnat_rewrite`)

```bash
make lab 04-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized / defensive config only)?

## Standards

- **PRIMARY:** RFC 1918 — private addressing + NAT rewrite sketch
- See also track [REFERENCES.md](../REFERENCES.md)
