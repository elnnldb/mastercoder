# Secure SDLC — standards & framework references

Lifecycle/process citations for AppSec gates. Pair with [`../controls/`](../controls/) (controls) and [`../appsec-assessment/`](../appsec-assessment/) (authorized assessment).

Primary portals: [NIST SSDF](https://csrc.nist.gov/Projects/ssdf), [OWASP SAMM](https://owaspsamm.org/), [OWASP ASVS](https://owasp.org/www-project-application-security-verification-standard/).

## Module map

| Module | Standard | Notes |
|--------|----------|-------|
| 00-appsec-mindset | [NIST SSDF SP 800-218](https://csrc.nist.gov/pubs/sp/800/218/final); [OWASP SAMM](https://owaspsamm.org/) | Secure development practices; maturity mindset |
| 01-security-requirements | [OWASP ASVS](https://owasp.org/www-project-application-security-verification-standard/); [ISO/IEC 27034](https://www.iso.org/standard/44378.html) | Verification requirements as security stories; appsec process |
| 02-threat-modeling-stride | [NIST SP 800-154](https://csrc.nist.gov/pubs/sp/800/154/final); STRIDE (Microsoft, industry) | Threat modeling guide; category checklist |
| 03-secure-design-reviews | [OWASP ASVS](https://owasp.org/www-project-application-security-verification-standard/); [ISO/IEC 27034](https://www.iso.org/standard/44378.html); [NIST SSDF SP 800-218](https://csrc.nist.gov/pubs/sp/800/218/final) PW.1 | Design/architecture review practices |
| 04-sast-patterns | [OWASP ASVS](https://owasp.org/www-project-application-security-verification-standard/); [CWE](https://cwe.mitre.org/); [NIST SSDF SP 800-218](https://csrc.nist.gov/pubs/sp/800/218/final) PW.7 | Static analysis finding classes |
| 05-dependency-sbom-cve | [NTIA SBOM](https://www.ntia.gov/page/software-bill-materials); [CycloneDX](https://cyclonedx.org/); [CVE](https://www.cve.org/) / NVD | SBOM + vulnerability identification |
| 06-secrets-scanning | [OWASP ASVS](https://owasp.org/www-project-application-security-verification-standard/); [CWE-798](https://cwe.mitre.org/data/definitions/798.html) | Detect hard-coded / leaked credentials in fixtures |
| 07-secure-coding-gates | [OWASP ASVS](https://owasp.org/www-project-application-security-verification-standard/); [CERT coding standards](https://wiki.sei.cmu.edu/confluence/display/seccode/SEI+CERT+Coding+Standards); [NIST SSDF SP 800-218](https://csrc.nist.gov/pubs/sp/800/218/final) PW.5 | Secure coding practice gates |
| 08-authn-authz-design | [OWASP ASVS](https://owasp.org/www-project-application-security-verification-standard/) V2/V4; [NIST SP 800-63B](https://pages.nist.gov/800-63-3/sp800-63b.html) | Authn/authz design verification |
| 09-crypto-correct-use-gates | [OWASP ASVS](https://owasp.org/www-project-application-security-verification-standard/) V6; [FIPS 140-3](https://csrc.nist.gov/pubs/fips/140/3/final); [RFC 5116](https://datatracker.ietf.org/doc/html/rfc5116) | Crypto misuse gates; approved modules / AEAD |
| 10-dast-smoke-checklist | [OWASP WSTG](https://owasp.org/www-project-web-security-testing-guide/); [OWASP ASVS](https://owasp.org/www-project-application-security-verification-standard/) | Dynamic smoke checks on fixtures (not live exploit) |
| 11-code-review-security | [OWASP Code Review Guide](https://owasp.org/www-project-code-review-guide/); [CWE](https://cwe.mitre.org/) | Human review checklists mapped to weaknesses |
| 12-security-test-cases | [OWASP ASVS](https://owasp.org/www-project-application-security-verification-standard/); [OWASP WSTG](https://owasp.org/www-project-web-security-testing-guide/) | Negative/authz deny cases as verification |
| 13-ci-security-pipeline | [NIST SSDF SP 800-218](https://csrc.nist.gov/pubs/sp/800/218/final) PW.4/PW.5/PW.7 | Automated checks in CI; fail-closed policy |
| 14-release-attestation | [NIST SSDF SP 800-218](https://csrc.nist.gov/pubs/sp/800/218/final) PS; [SLSA](https://slsa.dev/); [in-toto](https://in-toto.io/) (industry) | Provenance / attestation for releases |
| 15-incident-vuln-mgmt | [NIST SP 800-61 Rev. 2](https://csrc.nist.gov/pubs/sp/800/61/r2/final); [ISO/IEC 29147](https://www.iso.org/standard/72311.html); [ISO/IEC 30111](https://www.iso.org/standard/69725.html) | Incident handling; vulnerability disclosure & handling |
| 16-training-metrics | [OWASP SAMM](https://owaspsamm.org/); [NIST SSDF SP 800-218](https://csrc.nist.gov/pubs/sp/800/218/final) PO | Coverage / maturity metrics for AppSec program |

## Cross-cutting

| Topic | Standard | Notes |
|-------|----------|-------|
| SSDF | [NIST SP 800-218](https://csrc.nist.gov/pubs/sp/800/218/final) | Primary US federal secure SDLC framework |
| Maturity | [OWASP SAMM](https://owaspsamm.org/) | Software Assurance Maturity Model |
| Verification | [OWASP ASVS](https://owasp.org/www-project-application-security-verification-standard/) | Requirement catalog for gates |
| App security | [ISO/IEC 27034](https://www.iso.org/standard/44378.html) | Organizational application security |
| Controls catalog | [NIST SP 800-53 Rev. 5](https://csrc.nist.gov/pubs/sp/800/53/r5/upd1/final) | Map SDLC practices to enterprise controls |
