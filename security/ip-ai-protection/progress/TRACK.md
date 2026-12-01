# Progress tracker

Mark `[x]` when green **and** you can explain without looking.

## 00 — ip / ai mindset
- [ ] 00-01 IP kinds vs AI outputs
- [ ] 00-02 Fail-closed publish gates

## 01 — ownership & training-data provenance
- [ ] 01-01 Dataset license record
- [ ] 01-02 Allow/deny train gate

## 02 — license compat matrix
- [ ] 02-01 SPDX express parse
- [ ] 02-02 Compat conflict detect

## 03 — code snippet origin scan
- [ ] 03-01 Hash overlap vs corpus
- [ ] 03-02 N-gram overlap sketch

## 04 — model card IP fields
- [ ] 04-01 Intended use + training summary
- [ ] 04-02 Restrictions gate

## 05 — output filter copyright suspect
- [ ] 05-01 Quote-length gate
- [ ] 05-02 Known-phrase gate

## 06 — watermark detect sketch
- [ ] 06-01 Bit-pattern mark fields
- [ ] 06-02 Statistical mark fields

## 07 — prompt caching confidentiality
- [ ] 07-01 Tenant-keyed cache
- [ ] 07-02 Cross-tenant isolation deny

## 08 — rag corpus ACL
- [ ] 08-01 Doc ACL model
- [ ] 08-02 Retrieve filter by ACL

## 09 — trade-secret egress gate
- [ ] 09-01 Secret-pattern detect
- [ ] 09-02 Destination allowlist

## 10 — employee AI-use policy
- [ ] 10-01 Approved tools catalog
- [ ] 10-02 Shadow-AI deny

## 11 — third-party ToS ingest gate
- [ ] 11-01 ToS risk flags (policy data)
- [ ] 11-02 Ingest allow/deny

## 12 — generated-code SBOM link
- [ ] 12-01 AI-assisted commit attribution
- [ ] 12-02 Attribution required gate

## 13 — DMCA takedown workflow sketch
- [ ] 13-01 Notice → preserve → remove states
- [ ] 13-02 State transitions validate

## 14 — model-weight access control
- [ ] 14-01 Role → export permission
- [ ] 14-02 Export deny without clearance

## 15 — eval leakage prevention
- [ ] 15-01 Test-set membership check
- [ ] 15-02 Contamination gate

## 16 — delivery IP review gate
- [ ] 16-01 IP checklist items
- [ ] 16-02 Release blocked without checklist

## Capstones
- [ ] license-compat-checker
- [ ] provenance-gate
- [ ] output-copyright-filter
- [ ] rag-acl-retriever
- [ ] trade-secret-egress
- [ ] ip-release-checklist
