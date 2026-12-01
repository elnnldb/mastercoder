# Progress tracker

Mark `[x]` when green **and** you can explain without looking.

## 00 — pki mindset
- [ ] 00-01 Trust anchor pin
- [ ] 00-02 Fail-closed validate

## 01 — x509 tbs fields sketch
- [ ] 01-01 TBS structs
- [ ] 01-02 TLV parse sketch

## 02 — san / eku extensions
- [ ] 02-01 SAN DNS/URI
- [ ] 02-02 EKU auth gates

## 03 — chain build path
- [ ] 03-01 Leaf→inter→root
- [ ] 03-02 Max path length

## 04 — name constraints policy
- [ ] 04-01 Permitted subtree
- [ ] 04-02 Excluded subtree

## 05 — crl parse sketch
- [ ] 05-01 Revoked serial list
- [ ] 05-02 thisUpdate freshness

## 06 — ocsp request/response sketch
- [ ] 06-01 CertID struct
- [ ] 06-02 Status good/revoked/unknown

## 07 — cert lifecycle
- [ ] 07-01 Lifecycle states
- [ ] 07-02 Transition gates

## 08 — ct sct sketch
- [ ] 08-01 SCT fields
- [ ] 08-02 SCT completeness gate

## 09 — v2x pki mindset
- [ ] 09-01 ITS station
- [ ] 09-02 Enrollment vs authorization

## 10 — ieee 1609.2 cert sketch
- [ ] 10-01 Certificate type
- [ ] 10-02 ToBeSigned fields

## 11 — etsi its cert sketch
- [ ] 11-01 Enrollment concepts
- [ ] 11-02 Authorization ticket fields

## 12 — v2x pseudonym batch
- [ ] 12-01 PSE batch issue
- [ ] 12-02 Linkage seed opaque

## 13 — v2x crl / misbehavior authority
- [ ] 13-01 V2X CRL structure
- [ ] 13-02 MA report catalog

## 14 — scms roles
- [ ] 14-01 SCMS role map
- [ ] 14-02 Role capability gate

## 15 — policy profile validate
- [ ] 15-01 keyUsage + EKU gate
- [ ] 15-02 Validity window

## 16 — delivery trust-store ops
- [ ] 16-01 Trust store version pin
- [ ] 16-02 Emergency distrust gate
