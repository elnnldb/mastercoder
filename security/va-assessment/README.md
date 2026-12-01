# Vulnerability Assessment — hardcore **authorized enterprise VA**

Become expert at **vulnerability assessment workflows** in Rust: ethics & RoE for scans,
asset inventory / CMDB, discovery from synthetic probe fixtures, scan policy profiles
(discovery / vuln / compliance), authenticated vs unauthenticated scan gates, plugin
catalogs, finding normalization, CVSS v3.1 vector parse + base-score sketch, severity SLA,
scan job lifecycle IR, repository / scan-zone mental models, export job / chunk sketches,
false-positive / accept-risk workflow, remediation ticket → verify rescan, compliance
control maps, executive severity×criticality reports, and continuous VA cadence + delta
gates — all host-runnable (`cargo test --workspace --lib`).

Vendor vocabulary (Tenable.sc / Tenable Vulnerability Management) is used as **industry
workflow language only** — no product lock-in, license, or API keys required.

## Ethics

**AUTHORIZED VA ONLY.** This track never includes exploit/PoC code, weaponized plugins,
WAF/scanner bypass, or real attack payloads. Findings are **metadata** (plugin id, CVE id,
CVSS vector, remediation text). Synthetic fixtures only. Fail-closed authorization.

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)
- Workflows: [WORKFLOWS.md](./WORKFLOWS.md)

Companion: [`../appsec-assessment/`](../appsec-assessment/), [`../purple-team/`](../purple-team/),
[`../controls/`](../controls/), [`../secure-sdlc/`](../secure-sdlc/).

```bash
cd mastercoder/security/va-assessment
make lab 00-01
cargo test --workspace --lib
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Ethics / RoE](./00-va-ethics-authorization/) | Fail-closed scan authorization |
| 01 | [Asset inventory](./01-asset-inventory-cmDB/) | Asset id / IP / criticality / owner |
| 02 | [Discovery sketch](./02-discovery-scan-sketch/) | Alive host set from probe fixtures |
| 03 | [Scan policies](./03-scan-policy-profiles/) | Discovery / vuln / compliance profiles |
| 04 | [Auth scan gate](./04-authenticated-scan-gate/) | Cred + scope → auth scan |
| 05 | [Plugin catalog](./05-plugin-catalog-index/) | plugin_id → family / severity / CVEs |
| 06 | [Finding normalize](./06-finding-normalize/) | Raw → canonical Finding |
| 07 | [CVSS parse](./07-cvss-vector-parse/) | Vector → metrics + score sketch |
| 08 | [Severity SLA](./08-severity-sla-map/) | Critical/High deadlines |
| 09 | [Scan job lifecycle](./09-scan-job-lifecycle/) | queued→running→completed→failed |
| 10 | [Repo / scan zone](./10-tenable-sc-style-repo/) | Repository + zone as data |
| 11 | [Export job](./11-tenable-vm-style-export/) | UUID export + chunks |
| 12 | [FP workflow](./12-false-positive-workflow/) | FP / accept-risk + expiry |
| 13 | [Remediation](./13-remediation-tracking/) | Ticket → verify rescan |
| 14 | [Compliance map](./14-compliance-audit-map/) | Plugin → control id |
| 15 | [Executive report](./15-report-executive-ops/) | Severity × criticality counts |
| 16 | [Continuous VA](./16-delivery-continuous-va/) | Cadence + delta-new gate |

## Rules

- Authorized environments only; RoE fail-closed.
- Synthetic fixtures only; label fixtures.
- Findings are metadata — never exploit/PoC/payload code.
- No WAF/scanner bypass or weaponized plugins.
- Vendor terms = workflow vocabulary, not product lock-in.
