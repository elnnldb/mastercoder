# Progress tracker

Mark `[x]` when green **and** you can explain without looking.

## 00 — ci/cd mindset
- [ ] 00-01 Pipeline as code
- [ ] 00-02 Fail-closed gates

## 01 — pipeline stages ir
- [ ] 01-01 Stage IR enum
- [ ] 01-02 Stage order validate

## 02 — artifact hash & attestation
- [ ] 02-01 SHA-256 digest shape
- [ ] 02-02 Attestation envelope fields

## 03 — sbom generate & consume
- [ ] 03-01 purl list generate
- [ ] 03-02 SBOM consume gate

## 04 — provenance slsa sketch
- [ ] 04-01 Builder id
- [ ] 04-02 Materials list

## 05 — sigstore verify sketch
- [ ] 05-01 Signature present
- [ ] 05-02 Identity allowlist

## 06 — admission policy gate
- [ ] 06-01 Require attestation
- [ ] 06-02 Deploy blocked without attest

## 07 — secret scan ci gate
- [ ] 07-01 Secret pattern detect
- [ ] 07-02 Secret deny gate

## 08 — dependency diff break
- [ ] 08-01 SemVer major parse
- [ ] 08-02 Major bump blocks

## 09 — ephemeral runner isolation
- [ ] 09-01 Workspace dirty detect
- [ ] 09-02 Wipe gate

## 10 — matrix build sketch
- [ ] 10-01 Matrix expand
- [ ] 10-02 Matrix job ids

## 11 — cache poison awareness
- [ ] 11-01 Cache key scope
- [ ] 11-02 Scope isolation check

## 12 — oidc federated cloud sketch
- [ ] 12-01 OIDC claims fields
- [ ] 12-02 Claim validate

## 13 — canary deploy gate
- [ ] 13-01 Metrics threshold
- [ ] 13-02 Canary gate

## 14 — rollback revision pin
- [ ] 14-01 Revision pin
- [ ] 14-02 Rollback to pin

## 15 — delivery provenance consumer
- [ ] 15-01 Chain fields
- [ ] 15-02 Admission verifies chain

## Capstones
- [ ] pipeline-ir
- [ ] sbom-gate
- [ ] admission-attestor
- [ ] secret-scan-ci
- [ ] canary-rollback
- [ ] provenance-chain
