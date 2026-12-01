# Hardcore programmer alignment — Secure SDLC

Not “add a scanner.” **Run AppSec as an engineering lifecycle** — requirements, threat models,
design reviews, implementation gates, verification, attested release, and vuln response.

```
requirements ──► design ──► implement ──► verify ──► release ──► respond
     │              │            │            │          │           │
  stories/     STRIDE/DFD    coding/RBAC   SAST/SBOM   checksum   CVE SLA
  abuse cases  trust edges   crypto gates  secrets/CI  provenance training
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| Mindset / CIA | 00 | Abuse cases before code |
| Requirements | 01 | Testable security stories |
| Threat model | 02 | STRIDE checklist complete |
| Design review | 03 | Trust boundaries named |
| SAST | 04 | Dangerous sinks → findings |
| Supply chain | 05 | HIGH CVE fails release |
| Secrets | 06 | Fixture leaks fail CI |
| Coding gates | 07 | Deny-by-default validation |
| Authz design | 08 | RBAC matrix + anti-escalation |
| Crypto policy | 09 | No ECB/MD5 |
| DAST smoke | 10 | Security headers present |
| Review | 11 | Weighted checklist score |
| Security tests | 12 | Negative cases first-class |
| CI pipeline | 13 | Aggregate fail on HIGH |
| Attestation | 14 | Digest + provenance seal |
| Vuln mgmt | 15 | Intake + SLA breach |
| Metrics | 16 | Control coverage → gaps |

## Explicit non-goals

- Exploit development / attack kits
- Unauthorized scanning of systems you do not own
- Real secret hunting outside teaching fixtures
