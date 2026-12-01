# Hardcore programmer alignment — Authorized vulnerability assessment

Not “learn to hack.” **Own enterprise VA scanner workflows for defense** — RoE, asset
inventory, discovery fixtures, scan policies, auth-scan gates, plugin catalogs, finding
normalization, CVSS triage, SLA, job lifecycle, repository/zone models, exports,
false-positive workflow, remediation tracking, compliance maps, executive reports,
continuous cadence.

## Ethics wall

| Allowed | Forbidden |
|---------|-----------|
| RoE + written-auth scan gates | Exploit / PoC / weaponized plugins |
| Asset inventory / CMDB structs | Unauthorized scanning |
| Synthetic probe / finding fixtures | Real attack payloads |
| Plugin/CVE/CVSS **metadata** | WAF / scanner bypass cookbooks |
| Policy / job / export IR | Credential dumping how-tos |
| FP / accept-risk with ticket + expiry | Live targeting of third-party systems |
| SLA + remediation + compliance maps | Product license/API key theft |

## How the pieces fit

```
00 Ethics/RoE ──► 01 Inventory ──► 02 Discovery ──► 03 Policy ──► 04 Auth gate
        │
        └──── 05 Plugin catalog ──► 06 Normalize ──► 07 CVSS ──► 08 SLA ──► 09 Jobs
                              │
         10 Repo/zone ──► 11 Export ──► 12 FP ──► 13 Remediation
                              │
         14 Compliance ──► 15 Executive report ──► 16 Continuous VA
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| Authorization | 00, 04 | Fail-closed RoE + auth-scan gate |
| Inventory / discovery | 01, 02 | CMDB + alive host set |
| Scanner IR | 03, 09, 10, 11 | Policy, jobs, repo/zone, export |
| Triage | 05–08, 12 | Plugin→finding→CVSS→SLA→FP |
| Delivery | 13–16 | Remediation → compliance → report → cadence |

## Tooling

| Command | Purpose |
|---------|---------|
| `make lab 00-01` | Test one lab filter |
| `./scripts/run-lab.sh 00-01` | Same |
| `make test` / `cargo test --workspace --lib` | All modules |
| `make progress` | TRACK reminder |

## Capstones

See [`projects/README.md`](./projects/README.md).
