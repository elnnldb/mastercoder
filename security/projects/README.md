# Capstones (Rust)

Implement in **Rust**; defensive only.

| Project | Proves | Depends |
|---------|--------|---------|
| [`threat-model-lite`](./threat-model-lite/BRIEF.md) | STRIDE + DFD controls for a small API | 00, 01 |
| [`secure-login-sketch`](./secure-login-sketch/BRIEF.md) | Hash/verify + RBAC session gate | 03, 04, 14 |
| [`acl-rate-limit-gateway`](./acl-rate-limit-gateway/BRIEF.md) | ACL + token bucket at edge | 08, 09 |
| [`sbom-release-gate`](./sbom-release-gate/BRIEF.md) | SBOM parse + CVE/license + checksum | 06, 17 |
| [`pii-redaction-pipeline`](./pii-redaction-pipeline/BRIEF.md) | Classify, mask, redact logs | 10, 12, 13 |
| [`ir-runbook-checklist`](./ir-runbook-checklist/BRIEF.md) | Triage + containment order | 15, 16 |

## Definition of expert

All labs green, teach checkpoints, ≥3 capstones — including one authz and one release/SBOM.
