# 05 — trust/untrust/dmz matrix

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable rule engines and proxy pipeline sketches. No exploit/bypass PoCs; no live nftables/iptables mutation.**

Zone policy maps source and destination trust levels into allow/deny before per-flow ACLs. Flat “any/any” rulesets fail silently under growth; a zone matrix makes segmentation (PCI, DMZ, corporate) reviewable and catches accidental trust→untrust openings.

## Mental model

trust/untrust/dmz matrix.

## Diagram

```text
                 TO →
            trust   dmz    untrust
  FROM
  trust      allow  limited  deny*
  dmz        allow  allow    limited
  untrust    deny   limited  deny

  * deny by default on trust → untrust unless an explicit service hole exists

  packet (src_zone, dst_zone)
           │
           ▼
     matrix[src][dst] ──► allow | limited | deny
```

## Labs

- `05-01` — Trust / untrust / DMZ zone matrix (`lab_05_01_zone_matrix`)
- `05-02` — Zone-pair policy lookup (`lab_05_02_zone_lookup`)

```bash
make lab 05-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized / defensive config only)?

## Standards

- **PRIMARY:** PCI DSS network segmentation concepts (high-level)
- See also track [REFERENCES.md](../REFERENCES.md)
