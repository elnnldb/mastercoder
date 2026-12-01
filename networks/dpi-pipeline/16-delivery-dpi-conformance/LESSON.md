# 16 — goldens + lossless accept-path conformance gate

**AUTHORIZED LAB / NETWORK DEFENSE ONLY — no unauthorized sniffing, no TLS MITM attack kits, no malware C2 weaponization.**

## Mental model

Delivery: golden frames + lossless accept-path gate.

## Diagram

```text
  golden frames ──► parse/accept path
       │
       ▼ all goldens green + drop counters explicit?
              │
              ▼ ConformanceGate::Pass | Fail
```

## Labs

- `16-01` — Golden frame lossless accept (`lab_16_01_golden_lossless_accept`)
- `16-02` — Conformance checklist gate (`lab_16_02_conformance_gate`)

```bash
make lab 16-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized network defense / lab only)?

## Standards

- **PRIMARY:** Conformance / golden-fixture practice for DPI accept path
- See also track [REFERENCES.md](../REFERENCES.md)
