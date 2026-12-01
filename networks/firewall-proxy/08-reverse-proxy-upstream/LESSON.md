# 08 — host → upstream pool

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable rule engines and proxy pipeline sketches. No exploit/bypass PoCs; no live nftables/iptables mutation.**

## Mental model

host → upstream pool.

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

- `08-01` — Host header → upstream map (`lab_08_01_host_upstream`)
- `08-02` — Upstream pool pick (`lab_08_02_upstream_pool`)

```bash
make lab 08-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized / defensive config only)?

## Standards

- **PRIMARY:** RFC 7230 — Host / reverse-proxy routing
- See also track [REFERENCES.md](../REFERENCES.md)
