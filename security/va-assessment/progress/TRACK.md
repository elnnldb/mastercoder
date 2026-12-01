# Progress tracker

Mark `[x]` when green **and** you can explain without looking.

## 00 — va ethics & authorization
- [ ] 00-01 RoE + written-auth gate for scans
- [ ] 00-02 Target in written scope

## 01 — asset inventory / cmdb
- [ ] 01-01 Asset id / IP / host / criticality / owner
- [ ] 01-02 Lookup by id and host

## 02 — discovery scan sketch
- [ ] 02-01 Probe result fixture schema
- [ ] 02-02 Alive host set from probes

## 03 — scan policy profiles
- [ ] 03-01 Discovery / vuln / compliance kinds
- [ ] 03-02 Policy profile structs

## 04 — authenticated scan gate
- [ ] 04-01 Credential present check
- [ ] 04-02 Cred + scope → auth scan

## 05 — plugin catalog index
- [ ] 05-01 Plugin id → family / severity / CVEs
- [ ] 05-02 Catalog index lookup

## 06 — finding normalize
- [ ] 06-01 Raw scanner finding fixture
- [ ] 06-02 Raw → canonical Finding

## 07 — cvss vector parse
- [ ] 07-01 CVSS v3.1 vector → metrics map
- [ ] 07-02 Base score sketch from metrics

## 08 — severity sla map
- [ ] 08-01 Critical / High / Medium / Low rank
- [ ] 08-02 Critical/High remediation deadlines

## 09 — scan job lifecycle
- [ ] 09-01 queued→running→completed→failed
- [ ] 09-02 Valid state transitions

## 10 — scanner-repo / scan-zone model
- [ ] 10-01 Repository mental model as data
- [ ] 10-02 Scan zone ↔ repository binding

## 11 — export job / chunk sketch
- [ ] 11-01 UUID export job sketch
- [ ] 11-02 Chunked export pages

## 12 — false-positive workflow
- [ ] 12-01 Accept risk / FP with ticket
- [ ] 12-02 FP / accept-risk expiry gate

## 13 — remediation tracking
- [ ] 13-01 Finding → ticket linkage
- [ ] 13-02 Verify via rescan status

## 14 — compliance audit map
- [ ] 14-01 Plugin → control id map
- [ ] 14-02 Control coverage from plugins

## 15 — executive / ops report
- [ ] 15-01 Counts by severity
- [ ] 15-02 Rollup by asset criticality

## 16 — continuous va delivery
- [ ] 16-01 Scan schedule cadence
- [ ] 16-02 Delta-new findings gate
