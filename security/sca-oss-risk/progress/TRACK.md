# Progress tracker

Mark `[x]` when green **and** you can explain without looking.

## 00 — sca product mindset
- [ ] 00-01 SCA pipeline stages
- [ ] 00-02 Fail-closed release

## 01 — dependency manifest parse
- [ ] 01-01 Cargo.lock-like parse
- [ ] 01-02 package-lock–like parse

## 02 — purl package identity
- [ ] 02-01 Build PURL
- [ ] 02-02 Normalize PURL

## 03 — transitive graph resolve
- [ ] 03-01 Build dep graph
- [ ] 03-02 Depth classify

## 04 — license spdx detect
- [ ] 04-01 Declared → SPDX
- [ ] 04-02 NOASSERTION / unknown

## 05 — license policy deny/allow
- [ ] 05-01 Deny-list check
- [ ] 05-02 GPL vs Apache conflict

## 06 — vulnerability db match sketch
- [ ] 06-01 CVE package match
- [ ] 06-02 Version range hit

## 07 — cvss severity rollups
- [ ] 07-01 Score → severity
- [ ] 07-02 Component max severity

## 08 — snippet/binary match sketch
- [ ] 08-01 Hash corpus hit
- [ ] 08-02 N-gram corpus hit

## 09 — sbom cyclonedx minimal
- [ ] 09-01 Emit components[]
- [ ] 09-02 Parse components[]

## 10 — policy profile security+legal
- [ ] 10-01 Security gate
- [ ] 10-02 Security AND legal

## 11 — fix ticket remediation
- [ ] 11-01 Finding → ticket
- [ ] 11-02 Upgrade advice

## 12 — ci sca gate
- [ ] 12-01 Fail on CRITICAL
- [ ] 12-02 Fail on denied license

## 13 — container layer deps sketch
- [ ] 13-01 Layer → packages
- [ ] 13-02 Merge layer inventory

## 14 — ai-generated code oss risk
- [ ] 14-01 AI-assisted file flag
- [ ] 14-02 SCA scan required

## 15 — aspm risk rollup sketch
- [ ] 15-01 Severity counts
- [ ] 15-02 App posture

## 16 — delivery sca release report
- [ ] 16-01 Executive counts
- [ ] 16-02 Blocked components list

## Capstones
- [ ] lockfile-inventory
- [ ] purl-normalizer
- [ ] license-policy-engine
- [ ] cve-range-matcher
- [ ] cyclonedx-sbom-lite
- [ ] sca-ci-gate
