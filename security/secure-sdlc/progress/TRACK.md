# Progress tracker

Mark `[x]` when green (`cargo test`) **and** you can explain without looking.

## 00 — AppSec mindset
- [ ] 00-01 CIA triad classify assets
- [ ] 00-02 Abuse case sketch from happy path

## 01 — Security requirements
- [ ] 01-01 Security user stories
- [ ] 01-02 Abuse cases as structured data

## 02 — Threat modeling STRIDE
- [ ] 02-01 STRIDE checklist engine
- [ ] 02-02 Element → threat map

## 03 — Secure design reviews
- [ ] 03-01 Trust boundary inventory
- [ ] 03-02 Data-flow nodes + edges

## 04 — SAST patterns
- [ ] 04-01 Dangerous sink detection
- [ ] 04-02 Taint-ish token stream scan

## 05 — Dependency SBOM + CVE
- [ ] 05-01 SBOM component parse
- [ ] 05-02 CVE severity release gate

## 06 — Secrets scanning
- [ ] 06-01 API key regex detectors
- [ ] 06-02 Scan fixtures YOU create

## 07 — Secure coding gates
- [ ] 07-01 Input validation policy engine
- [ ] 07-02 Deny-by-default field gate

## 08 — Authn/authz design
- [ ] 08-01 RBAC matrix checks
- [ ] 08-02 Role escalation guard

## 09 — Crypto correct-use gates
- [ ] 09-01 Forbid ECB/MD5 config flags
- [ ] 09-02 Approved algorithm allowlist

## 10 — DAST smoke checklist
- [ ] 10-01 HTTP security header checklist
- [ ] 10-02 Fixture response header gate

## 11 — Code review security
- [ ] 11-01 Security review checklist
- [ ] 11-02 Checklist scoring

## 12 — Security test cases
- [ ] 12-01 Negative tests as first-class
- [ ] 12-02 Authz deny suite

## 13 — CI security pipeline
- [ ] 13-01 Gate aggregator
- [ ] 13-02 Fail build on HIGH

## 14 — Release attestation
- [ ] 14-01 Artifact checksum
- [ ] 14-02 Provenance record

## 15 — Incident / vuln mgmt
- [ ] 15-01 CVE intake normalize
- [ ] 15-02 Triage SLA clock

## 16 — Training metrics
- [ ] 16-01 Control coverage metrics
- [ ] 16-02 Training gap report

## Capstones
- [ ] threat-model-gate
- [ ] sast-sink-scanner
- [ ] sbom-cve-gate
- [ ] secrets-ci-detector
- [ ] release-attestation-kit
- [ ] vuln-triage-sla
