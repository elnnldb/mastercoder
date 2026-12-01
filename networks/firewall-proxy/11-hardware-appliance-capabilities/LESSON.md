# 11 — ASIC/offload/throughput catalog

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable rule engines and proxy pipeline sketches. No exploit/bypass PoCs; no live nftables/iptables mutation.**

## Mental model

ASIC/offload/throughput catalog.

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

- `11-01` — ASIC / offload capability catalog (`lab_11_01_asic_catalog`)
- `11-02` — Throughput capability compare (`lab_11_02_throughput_compare`)

```bash
make lab 11-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized / defensive config only)?

## Standards

- **PRIMARY:** Vendor-neutral appliance capability concepts
- See also track [REFERENCES.md](../REFERENCES.md)
