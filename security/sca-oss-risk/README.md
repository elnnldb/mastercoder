# SCA / OSS risk — hardcore **Black Duck–like product core** (Rust)

Become expert at the **Software Composition Analysis (SCA)** product domain in Rust:
dependency inventory from lockfiles, Package URL (purl) identity, transitive graph
depth, SPDX license detect + deny/allow policy, synthetic CVE/version-range matching,
CVSS severity rollups, snippet/binary “knowledge base” match sketches, minimal
CycloneDX SBOM emit/parse, security+legal policy AND gates, fix-ticket remediation
advice, CI SCA gates (CRITICAL / denied license), container-layer package IR,
AI-assisted code → SCA-required flags (companion to IP/AI protection), ASPM-style
risk posture rollups, and executive SCA release reports — all **host-testable**
(`cargo test --workspace --lib`).

> Products like **Black Duck SCA** / Polaris-class AppSec platforms combine dependency
> inventory, license risk, CVE matching, policy, and reporting. This track builds
> **vendor-neutral cores** of that product idea — teach the domain, do not reverse-engineer
> a vendor. Real NVD feeds / production scanners are industry follow-ons.

## Ethics

**DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.**
Teach inventory, license compliance, vulnerability matching, SBOM, and fail-closed
policy gates. Never pirate-license bypass, exploit kits, or malware.

## Links

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

```bash
cd mastercoder/security/sca-oss-risk
make lab 00-01
cargo test --workspace --lib
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [SCA mindset](./00-sca-product-mindset/) | Inventory→match→policy→gate; fail-closed |
| 01 | [Manifest parse](./01-dependency-manifest-parse/) | Cargo.lock / npm lock → DepIR |
| 02 | [PURL identity](./02-purl-package-identity/) | pkg:cargo / pkg:npm normalize |
| 03 | [Transitive graph](./03-transitive-graph-resolve/) | Direct vs transitive depth |
| 04 | [License SPDX](./04-license-spdx-detect/) | Declared → SPDX / NOASSERTION |
| 05 | [License policy](./05-license-policy-deny-allow/) | Deny list + GPL/Apache conflict |
| 06 | [Vuln match](./06-vulnerability-db-match-sketch/) | CVE + version range (synthetic) |
| 07 | [CVSS rollups](./07-cvss-severity-rollups/) | Score bands → component max |
| 08 | [Snippet/binary match](./08-snippet-binary-match-sketch/) | Hash/n-gram KB hit sketch |
| 09 | [CycloneDX SBOM](./09-sbom-cyclonedx-minimal/) | components[] emit/parse |
| 10 | [Policy profile](./10-policy-profile-security-legal/) | Security ∧ legal gates |
| 11 | [Fix tickets](./11-fix-ticket-remediation/) | Finding → upgrade advice |
| 12 | [CI SCA gate](./12-ci-sca-gate/) | Fail on CRITICAL / denied license |
| 13 | [Container layers](./13-container-layer-deps-sketch/) | Layer → package IR merge |
| 14 | [AI code OSS risk](./14-ai-generated-code-oss-risk/) | AI-assisted → SCA required |
| 15 | [ASPM rollup](./15-aspm-risk-rollup-sketch/) | App findings posture |
| 16 | [Release report](./16-delivery-sca-release-report/) | Executive counts + blocked list |

## Capstones

See [`projects/`](./projects/).

## Companions

- [`../secure-sdlc/`](../secure-sdlc/) — gates / vuln SLA
- [`../controls/`](../controls/) — threat model → SDL
- [`../ip-ai-protection/`](../ip-ai-protection/) — AI provenance / SPDX / attribution
- [`../../engineering/cicd-supply-chain/`](../../engineering/cicd-supply-chain/) — supply-chain CI

## Rules

- Rust only; host-testable sketches — fixtures/mocks / synthetic DBs.
- Complete reference labs — blank & rebuild yourself (LTHW).
- Ethics: DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, pirate license bypass, or malware.
- Industry standards (SPDX, CycloneDX, purl, CVE/NVD, CVSS, OpenChain, NIST SSDF) are vocabulary — not vendor lock-in or legal advice.
