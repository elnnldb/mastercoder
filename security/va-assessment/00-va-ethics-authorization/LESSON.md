# 00 — VA ethics & authorization

**AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.**

## Mental model

Enterprise vulnerability assessment workflows as **host-testable data and gates** —
authorization, inventory, discovery, policy, plugins, findings, CVSS, SLA, jobs,
exports, FP workflow, remediation, compliance map, reports, continuous cadence.
Vendor vocabulary (e.g. scanner repository / export job) is **industry workflow**,
not product lock-in. Synthetic fixtures only.

## Diagram

```text
  engagement request
       │
       ▼
  written authorization + scope / RoE
       │
       ├── in-scope  → proceed (logging / evidence)
       └── out-of-scope → STOP
```

## Labs

- `00-01` — RoE + written-auth gate for scans (`lab_00_01_roe_scan_gate`)
- `00-02` — Target in written scope (`lab_00_02_scan_authorization_check`)

```bash
make lab 00-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized VA / metadata only)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
