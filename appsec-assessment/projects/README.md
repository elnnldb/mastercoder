# Capstones (Rust)

Implement in **Rust**; authorized assessment methodology only.

**Ethics:** You only assess systems you own or have written authorization for.

| Project | Proves | Depends |
|---------|--------|---------|
| [`authorized-assessment-gate`](./authorized-assessment-gate/BRIEF.md) | RoE + written-auth + in-scope gate before any assess path | 00, 01, 02 |
| [`openapi-recon-inventory`](./openapi-recon-inventory/BRIEF.md) | Enumerate endpoints/forms from fixtures YOU provide | 03 |
| [`owasp-finding-pipeline`](./owasp-finding-pipeline/BRIEF.md) | Finding schema + OWASP class mapping + validation | 04, 05 |
| [`http-header-cookie-review`](./http-header-cookie-review/BRIEF.md) | Security headers + cookie flags on fixture HTTP responses | 06, 09 |
| [`cvss-report-pack`](./cvss-report-pack/BRIEF.md) | CVSS vector parse + severity band + structured report/exec summary | 11, 13 |
| [`retest-metrics-dashboard`](./retest-metrics-dashboard/BRIEF.md) | Retest pass/fail + findings burndown + MTTR | 14, 15 |

## Definition of expert

All labs green, teach checkpoints, ≥3 capstones — including the RoE gate and one report/retest project.
