# Capstone projects

Briefs only — you write the code. **DEFENSIVE PRODUCT ENGINEERING ONLY.**

| Project | Goal |
|---------|------|
| [lockfile-inventory](./lockfile-inventory/) | Parse Cargo.lock-like + npm lock-like lines → unified DepIR inventory report |
| [purl-normalizer](./purl-normalizer/) | Build + normalize pkg:cargo / pkg:npm PURLs; reject empty/invalid |
| [license-policy-engine](./license-policy-engine/) | Declared→SPDX + deny-list + GPL/Apache conflict → Allow/Deny report |
| [cve-range-matcher](./cve-range-matcher/) | Synthetic CVE DB: package match + inclusive version range → hit list |
| [cyclonedx-sbom-lite](./cyclonedx-sbom-lite/) | DepIR → CycloneDX-like components[] emit + round-trip parse |
| [sca-ci-gate](./sca-ci-gate/) | CI gate: Fail on CRITICAL findings or denied SPDX licenses |
