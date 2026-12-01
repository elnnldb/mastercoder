# 01 — Asset inventory / CMDB

**AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.**

## Mental model

Enterprise vulnerability assessment workflows as **host-testable data and gates** —
authorization, inventory, discovery, policy, plugins, findings, CVSS, SLA, jobs,
exports, FP workflow, remediation, compliance map, reports, continuous cadence.
Vendor vocabulary (e.g. scanner repository / export job) is **industry workflow**,
not product lock-in. Synthetic fixtures only.

## Diagram

```text
  authorized scope
       │
       ▼
  discover → test → evidence
       │
       ▼
  finding (severity / CVSS sketch) → retest
```

## Labs

- `01-01` — Asset id / IP / host / criticality / owner (`lab_01_01_asset_record`)
- `01-02` — Lookup by id and host (`lab_01_02_inventory_index`)

```bash
make lab 01-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized VA / metadata only)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
