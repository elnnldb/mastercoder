# 06 — defensive pattern/id match on slices (IDS-like)

**AUTHORIZED LAB / NETWORK DEFENSE ONLY — no unauthorized sniffing, no TLS MITM attack kits, no malware C2 weaponization.**

## Mental model

Defensive IDS-like rule match: pattern + rule id on payload slices.

## Diagram

```text
  payload slice
       │
       ▼
  rules[id, pattern] ── first hit ──► Hit{id} | Miss
       ▲ defensive IDS-like; not evasion
```

## Labs

- `06-01` — Substring pattern on slice (`lab_06_01_pattern_match_slice`)
- `06-02` — First matching rule id (`lab_06_02_rule_id_hit`)

```bash
make lab 06-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized network defense / lab only)?

## Standards

- **PRIMARY:** NIST SP 800-94 + Suricata/Snort *concepts* (match/id — NOT evade)
- See also track [REFERENCES.md](../REFERENCES.md)
