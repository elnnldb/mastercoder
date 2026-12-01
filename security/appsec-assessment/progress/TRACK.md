# Progress tracker

Mark `[x]` when green (`cargo test`) **and** you can explain without looking.

## 00 — Ethics & authorization
- [ ] 00-01 Rules of Engagement gate
- [ ] 00-02 Target in-scope check

## 01 — Scoping & asset inventory
- [ ] 01-01 Asset inventory records
- [ ] 01-02 In-scope asset filter

## 02 — Methodology phases (PTES-like)
- [ ] 02-01 PTES-like phase state machine
- [ ] 02-02 Valid phase transition table

## 03 — Recon inventory (fixture OpenAPI/HTML)
- [ ] 03-01 Enumerate endpoints from OpenAPI fixture
- [ ] 03-02 Inventory forms from HTML fixture

## 04 — Threat mapping (OWASP classes)
- [ ] 04-01 OWASP Top 10 class catalog
- [ ] 04-02 Map finding keywords to OWASP class

## 05 — Finding schema
- [ ] 05-01 Finding record (title/severity/evidence/remediation)
- [ ] 05-02 Validate finding completeness

## 06 — HTTP fixture review (headers/cookies)
- [ ] 06-01 Detect missing security headers on fixtures
- [ ] 06-02 Cookie flag review on fixtures

## 07 — Authz gap analysis (policy data)
- [ ] 07-01 Role × endpoint policy matrix
- [ ] 07-02 Detect missing authz checks in policy data

## 08 — Input handling review (encoders/allowlists)
- [ ] 08-01 Validate output encoder presence
- [ ] 08-02 Validate allowlist presence on inputs

## 09 — Session / token hygiene (fixtures)
- [ ] 09-01 Inspect token properties in fixtures
- [ ] 09-02 Session cookie hygiene checklist

## 10 — Business logic abuse cases (as data)
- [ ] 10-01 Enumerate abuse cases as data
- [ ] 10-02 Abuse-case control coverage

## 11 — Risk scoring (CVSS vector sketch)
- [ ] 11-01 Parse CVSS 3.1 vector string
- [ ] 11-02 Map vector metrics to severity band (sketch)

## 12 — Evidence handling / chain of custody
- [ ] 12-01 Chain of custody for assessment artifacts
- [ ] 12-02 Evidence integrity hash stub

## 13 — Report writing
- [ ] 13-01 Structured assessment report builder
- [ ] 13-02 Executive summary fields

## 14 — Retest verification
- [ ] 14-01 Retest verification checklist
- [ ] 14-02 Pass/fail remediation verification

## 15 — Program metrics (burndown / MTTR)
- [ ] 15-01 Findings burndown series
- [ ] 15-02 Mean time to remediate (MTTR)

## 16 — Vuln catalog (core mechanisms)
- [ ] 16-01 VulnMechanism schema + completeness
- [ ] 16-02 Injection family + XSS types
- [ ] 16-03 Access / parse / misconfig mechanisms

## 17 — Vuln catalog (auth & session)
- [ ] 17-01 Authn failures, MFA classes, password storage
- [ ] 17-02 Session fixation/hijack checks + stuffing awareness

## 18 — Vuln catalog (API & cloud)
- [ ] 18-01 BOLA / BFLA / exposure / rate limiting
- [ ] 18-02 JWT checklist, metadata SSRF, CORS checklist

## 19 — WSTG coverage map
- [ ] 19-01 WSTG category → catalog/module map
- [ ] 19-02 Coverage % helper + gap list

## Capstones
- [ ] authorized-assessment-gate
- [ ] openapi-recon-inventory
- [ ] owasp-finding-pipeline
- [ ] http-header-cookie-review
- [ ] cvss-report-pack
- [ ] retest-metrics-dashboard

