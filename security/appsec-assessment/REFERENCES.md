# AppSec Assessment — standards & methodology references

**Authorized assessment only.** Citations support methodology, taxonomy, scoring, and reporting — not exploit development.

Primary portals: [PTES](http://www.pentest-standard.org/), [OWASP WSTG](https://owasp.org/www-project-web-security-testing-guide/), [FIRST CVSS](https://www.first.org/cvss/), [OWASP Top 10](https://owasp.org/www-project-top-ten/).

## Module map

| Module | Standard | Notes |
|--------|----------|-------|
| 00-ethics-authorization | [PTES](http://www.pentest-standard.org/) Pre-engagement; written Rules of Engagement (industry/legal) | Authorization gate before any assess path |
| 01-scoping-assets | [PTES](http://www.pentest-standard.org/) Pre-engagement Interactions; [OWASP WSTG](https://owasp.org/www-project-web-security-testing-guide/) | Scope, assets, in/out boundaries |
| 02-methodology-phases | [PTES](http://www.pentest-standard.org/) Technical Guidelines | Phase machine: intelligence → threat modeling → vulnerability analysis → … |
| 03-recon-inventory | [OWASP WSTG](https://owasp.org/www-project-web-security-testing-guide/) Information Gathering; [OpenAPI Specification](https://spec.openapis.org/oas/latest.html) | Fixture OpenAPI/HTML enumeration (no unauthorized live scan) |
| 04-threat-mapping-owasp | [OWASP Top 10](https://owasp.org/www-project-top-ten/); [CWE](https://cwe.mitre.org/) | Map findings to OWASP classes / CWE IDs |
| 05-finding-schema | [CWE](https://cwe.mitre.org/); [CVSS v3.1 Specification](https://www.first.org/cvss/v3.1/specification-document); [OWASP ASVS](https://owasp.org/www-project-application-security-verification-standard/) | Structured findings: ID, evidence, remediation |
| 06-http-fixture-review | [OWASP WSTG](https://owasp.org/www-project-web-security-testing-guide/); [RFC 9110](https://datatracker.ietf.org/doc/html/rfc9110); [RFC 6265](https://datatracker.ietf.org/doc/html/rfc6265) | HTTP semantics; cookie attributes (Secure/HttpOnly/SameSite) |
| 07-authz-gap-analysis | [OWASP ASVS](https://owasp.org/www-project-application-security-verification-standard/) V4; [OWASP WSTG](https://owasp.org/www-project-web-security-testing-guide/) Authorization Testing | Policy vs role-matrix gaps (data), not exploit PoCs |
| 08-input-handling-review | [OWASP ASVS](https://owasp.org/www-project-application-security-verification-standard/) V5; [CWE](https://cwe.mitre.org/) injection classes; [OWASP Top 10](https://owasp.org/www-project-top-ten/) A03 | Encoder/allowlist presence checks |
| 09-session-token-hygiene | [OWASP ASVS](https://owasp.org/www-project-application-security-verification-standard/) V3; [NIST SP 800-63B](https://pages.nist.gov/800-63-3/sp800-63b.html) | Session binding, token entropy, logout/timeout |
| 10-business-logic-abuse-cases | [OWASP WSTG](https://owasp.org/www-project-web-security-testing-guide/) Business Logic Testing | Abuse cases as structured data / coverage |
| 11-risk-scoring-cvss-sketch | [CVSS v3.1 Specification](https://www.first.org/cvss/v3.1/specification-document) (FIRST) | Vector string parse + severity bands |
| 12-evidence-handling | [NIST SP 800-86](https://csrc.nist.gov/pubs/sp/800/86/final); chain-of-custody practice (industry) | Integrating forensic techniques into incident response (evidence integrity) |
| 13-report-writing | [PTES](http://www.pentest-standard.org/) Reporting; [OWASP](https://owasp.org/) reporting guidance (industry) | Exec summary, findings, remediation |
| 14-retest-verification | [PTES](http://www.pentest-standard.org/) / retest practices (industry); [OWASP ASVS](https://owasp.org/www-project-application-security-verification-standard/) | Pass/fail verification of remediations |
| 15-program-metrics | [OWASP SAMM](https://owaspsamm.org/); [PCI DSS](https://www.pcisecuritystandards.org/) (high-level reporting expectations) | Burndown, MTTR, program-level metrics |

## Cross-cutting

| Topic | Standard | Notes |
|-------|----------|-------|
| Methodology | [PTES](http://www.pentest-standard.org/) | Penetration Testing Execution Standard |
| Web testing | [OWASP WSTG](https://owasp.org/www-project-web-security-testing-guide/) | Web Security Testing Guide |
| Risk classes | [OWASP Top 10](https://owasp.org/www-project-top-ten/); [CWE](https://cwe.mitre.org/) | Taxonomy for remediation, not attack recipes |
| Scoring | [CVSS v3.1 SPEC](https://www.first.org/cvss/v3.1/specification-document) | FIRST official metric definitions |
| Verification | [OWASP ASVS](https://owasp.org/www-project-application-security-verification-standard/) | Expected secure behaviors to check |
| Card data (overview) | [PCI DSS](https://www.pcisecuritystandards.org/) | High-level assessment/reporting expectations only |
