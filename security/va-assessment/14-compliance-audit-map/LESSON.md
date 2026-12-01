# 14 — Compliance audit map

**AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.**

## Mental model

Enterprise vulnerability assessment workflows as **host-testable data and gates** —
authorization, inventory, discovery, policy, plugins, findings, CVSS, SLA, jobs,
exports, FP workflow, remediation, compliance map, reports, continuous cadence.
Vendor vocabulary (e.g. scanner repository / export job) is **industry workflow**,
not product lock-in. Synthetic fixtures only.

## Diagram

```text
  request (method + path + headers)
       │
       ▼
  route table (priority / specificity)
       │
       ▼
  plugin chain → upstream
```

## Labs

- `14-01` — Plugin → control id map (`lab_14_01_plugin_control`)
- `14-02` — Control coverage from plugins (`lab_14_02_coverage_report`)

```bash
make lab 14-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized VA / metadata only)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
