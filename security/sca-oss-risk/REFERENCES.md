# Standards & references — SCA / OSS risk

| Module | Standard / doc | Notes |
|--------|----------------|-------|
| `00-sca-product-mindset` | SCA product category (Black Duck–class); NIST SSDF supply chain (high-level) | Inventory→match→policy→gate |
| `01-dependency-manifest-parse` | Cargo.lock / npm package-lock concepts | Synthetic line IR only |
| `02-purl-package-identity` | **purl-spec** (Package URL) | pkg:cargo / pkg:npm normalize |
| `03-transitive-graph-resolve` | Dependency graph practice | Direct vs transitive depth |
| `04-license-spdx-detect` | **SPDX** License List | Declared → id / NOASSERTION |
| `05-license-policy-deny-allow` | OpenChain / SPDX policy practice | Deny list + conflict sketch |
| `06-vulnerability-db-match-sketch` | **CVE** / NVD concepts | Synthetic DB + range — not live feed |
| `07-cvss-severity-rollups` | **CVSS** v3/v4 score bands | Component max severity |
| `08-snippet-binary-match-sketch` | Industry KB / snippet match (SCA category) | Synthetic hash/n-gram only |
| `09-sbom-cyclonedx-minimal` | **CycloneDX** BOM | Minimal components[] |
| `10-policy-profile-security-legal` | Policy-as-code / OpenChain | Security ∧ legal |
| `11-fix-ticket-remediation` | Remediation / upgrade practice | Ticket + advice sketch |
| `12-ci-sca-gate` | CI quality gates; OWASP Dependency-Check *concepts* | Fail CRITICAL / denied license |
| `13-container-layer-deps-sketch` | Container SBOM / layer inventory practice | Synthetic layer IR |
| `14-ai-generated-code-oss-risk` | AI-assisted code + SCA; link IP/AI track | Scan-required flag |
| `15-aspm-risk-rollup-sketch` | ASPM / AppSec posture (high-level) | Severity counts → posture |
| `16-delivery-sca-release-report` | Release governance / SSDF reporting | Executive counts + blocked |

Primary anchors:

- **[SPDX License List](https://spdx.org/licenses/)** — license identifiers
- **[CycloneDX](https://cyclonedx.org/)** — SBOM / BOM specification
- **[Package URL (purl-spec)](https://github.com/package-url/purl-spec)** — package identity
- **CVE / [NVD](https://nvd.nist.gov/)** — vulnerability identity & CPE matching *concepts*
- **[CVSS](https://www.first.org/cvss/)** — severity scoring vocabulary
- **[OpenChain](https://www.openchainproject.org/)** — OSS compliance program vocabulary
- **[NIST SSDF](https://csrc.nist.gov/Projects/ssdf)** — secure software development / supply chain (high-level)
- **[OWASP Dependency-Check](https://owasp.org/www-project-dependency-check/)** — SCA *concepts* (defensive)
- **Black Duck SCA** — industry **product category** reference (vendor-neutral teaching — not product lock-in)

Labs are host-testable product-core sketches — **not legal advice**, exploit kits,
pirate license bypass, or malware.
