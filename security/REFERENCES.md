# Security — standards & framework references

Defensive engineering citations. Use OWASP/NIST/ISO for controls; RFCs where protocols matter. This track is **defense and hardening**, not exploitation.

Primary portals: [OWASP](https://owasp.org/), [NIST CSRC](https://csrc.nist.gov/), [MITRE CWE](https://cwe.mitre.org/), [IETF Datatracker](https://datatracker.ietf.org/).

## Module map

| Module | Standard | Notes |
|--------|----------|-------|
| 00-threat-modeling | [NIST SP 800-154](https://csrc.nist.gov/pubs/sp/800/154/final); STRIDE (Microsoft, industry) | Guide to data-centric system threat modeling |
| 01-secure-sdl | [NIST SSDF SP 800-218](https://csrc.nist.gov/pubs/sp/800/218/final); [OWASP SAMM](https://owaspsamm.org/) | Secure Software Development Framework; maturity model |
| 02-input-validation-injection-defense | [OWASP ASVS](https://owasp.org/www-project-application-security-verification-standard/); [OWASP Top 10](https://owasp.org/www-project-top-ten/); [CWE](https://cwe.mitre.org/) | Injection classes (e.g. CWE-89, CWE-78); input validation |
| 03-authn-authz-sessions | [OWASP ASVS](https://owasp.org/www-project-application-security-verification-standard/) V2/V4; [NIST SP 800-63B](https://pages.nist.gov/800-63-3/sp800-63b.html) | Authentication, session management, authenticator assurance |
| 04-secrets-management | [OWASP ASVS](https://owasp.org/www-project-application-security-verification-standard/); [NIST SP 800-57 Part 1 Rev. 5](https://csrc.nist.gov/pubs/sp/800/57/pt1/r5/final); [CWE-798](https://cwe.mitre.org/data/definitions/798.html) | Hard-coded credentials; key/secret handling |
| 05-memory-safe-patterns | [CERT C Coding Standard](https://wiki.sei.cmu.edu/confluence/display/c/SEI+CERT+C+Coding+Standard); [CWE](https://cwe.mitre.org/) memory classes | Bounds, lifetime, zeroization awareness |
| 06-supply-chain-sbom | [NTIA SBOM](https://www.ntia.gov/page/software-bill-materials); [SPDX](https://spdx.dev/); [CycloneDX](https://cyclonedx.org/) | SBOM formats and minimum elements |
| 07-network-tls-hardening-sketch | [RFC 8446](https://datatracker.ietf.org/doc/html/rfc8446); [NIST SP 800-52 Rev. 2](https://csrc.nist.gov/pubs/sp/800/52/r2/final) | TLS 1.3; guidelines for TLS implementations |
| 08-network-segmentation-acl | [NIST SP 800-53 Rev. 5](https://csrc.nist.gov/pubs/sp/800/53/r5/upd1/final) (AC/SC families) | Access control and system/communications protection |
| 09-ddos-rate-limit-defense | [NIST SP 800-53 Rev. 5](https://csrc.nist.gov/pubs/sp/800/53/r5/upd1/final) SC-5; OWASP rate-limiting guidance (industry) | Denial-of-service protection controls |
| 10-data-classification | [NIST SP 800-60 Vol. 1 Rev. 1](https://csrc.nist.gov/pubs/sp/800/60/v1r1/final); [ISO/IEC 27001:2022](https://www.iso.org/standard/27001) (high-level) | Information type categorization; ISMS context |
| 11-encryption-at-rest-transit | [FIPS 140-3](https://csrc.nist.gov/pubs/fips/140/3/final); [RFC 8446](https://datatracker.ietf.org/doc/html/rfc8446); [NIST SP 800-57 Part 1 Rev. 5](https://csrc.nist.gov/pubs/sp/800/57/pt1/r5/final) | Crypto modules; transit TLS; key lifecycle for rest |
| 12-privacy-minimization-pii | [NIST SP 800-122](https://csrc.nist.gov/pubs/sp/800/122/final); GDPR principles (high-level, regulatory) | Guide to protecting PII confidentiality |
| 13-logging-redaction-audit | [NIST SP 800-92](https://csrc.nist.gov/pubs/sp/800/92/final); OWASP Logging Cheat Sheet (industry) | Computer security log management |
| 14-xp-security-tests | [OWASP ASVS](https://owasp.org/www-project-application-security-verification-standard/); [OWASP WSTG](https://owasp.org/www-project-web-security-testing-guide/) | Verification requirements; testing methodology (defensive) |
| 15-incident-response-sketch | [NIST SP 800-61 Rev. 2](https://csrc.nist.gov/pubs/sp/800/61/r2/final) | Computer security incident handling guide |
| 16-compliance-controls-map | [NIST SP 800-53 Rev. 5](https://csrc.nist.gov/pubs/sp/800/53/r5/upd1/final); [ISO/IEC 27001:2022](https://www.iso.org/standard/27001); [PCI DSS](https://www.pcisecuritystandards.org/) (high-level) | Control catalogs; card-data requirements at overview depth |
| 17-delivery-secure-release | [NIST SSDF SP 800-218](https://csrc.nist.gov/pubs/sp/800/218/final); [SLSA](https://slsa.dev/) (industry) | Release integrity / provenance practices |

## Cross-cutting

| Topic | Standard | Notes |
|-------|----------|-------|
| Application security | [OWASP ASVS](https://owasp.org/www-project-application-security-verification-standard/) | Verification requirements by level |
| Risk taxonomy | [OWASP Top 10](https://owasp.org/www-project-top-ten/); [CWE](https://cwe.mitre.org/) | Common weakness enumeration |
| App security process | [ISO/IEC 27034](https://www.iso.org/standard/44378.html) | Application security framework (high-level) |
| Severity | [CVSS v3.1 Specification](https://www.first.org/cvss/v3.1/specification-document) | FIRST CVSS scoring (companion to assessment track) |
