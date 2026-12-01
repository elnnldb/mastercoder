# Standards & references — Authorized vulnerability assessment

| Module | Standard / doc | Notes |
|--------|----------------|-------|
| `00-va-ethics-authorization` | **PTES** / org RoE; **NIST SP 800-115** | Fail-closed scan authorization |
| `01-asset-inventory-cmDB` | Asset inventory / CMDB practice; **CIS** Controls (inventory) | Criticality + owner |
| `02-discovery-scan-sketch` | NIST SP 800-115 discovery concepts | Synthetic probe fixtures only |
| `03-scan-policy-profiles` | Enterprise scanner policy practice | Discovery / vuln / compliance |
| `04-authenticated-scan-gate` | Authenticated scanning practice | Cred handle + scope — no secrets |
| `05-plugin-catalog-index` | Scanner plugin catalog concepts | Metadata only |
| `06-finding-normalize` | Finding schema / IR practice | Raw → canonical |
| `07-cvss-vector-parse` | **CVSS v3.1** (FIRST.org) | Vector parse + educational score sketch |
| `08-severity-sla-map` | **NIST SP 800-40**; vuln SLA practice | Critical/High deadlines |
| `09-scan-job-lifecycle` | Scanner job IR practice | State machine |
| `10-tenable-sc-style-repo` | Industry repository / scan-zone vocabulary | Vendor-neutral data model |
| `11-tenable-vm-style-export` | Industry async export job vocabulary | UUID + chunks — no API keys |
| `12-false-positive-workflow` | Vuln management FP / accept-risk practice | Ticket + expiry |
| `13-remediation-tracking` | NIST SP 800-40 remediation | Ticket → verify rescan |
| `14-compliance-audit-map` | **CIS** controls high-level mapping | Plugin → control id |
| `15-report-executive-ops` | Exec reporting practice | Severity × criticality |
| `16-delivery-continuous-va` | Continuous assessment cadence | Delta-new findings gate |

Primary anchors: **CVSS v3.1**, **NIST SP 800-40**, **NIST SP 800-115**, **CIS Controls**
(high-level), **CVE/NVD** concepts, **PTES/OWASP** for scope boundaries. Tenable.sc /
Tenable Vulnerability Management named only as **workflow vocabulary**.
