# Progress tracker

Mark `[x]` when green **and** you can explain without looking.

## 00 — written authorization + scope gate; fail-closed
- [ ] 00-01 Written authorization record gate
- [ ] 00-02 Scope allowlist + fail-closed

## 01 — slot ring; explicit drop counter — never silent loss
- [ ] 01-01 Fixed-slot capture ring
- [ ] 01-02 Ring-full → explicit drop counter

## 02 — exact Ethernet/IPv4 header spans; reject truncated
- [ ] 02-01 Ethernet II header span
- [ ] 02-02 IPv4 header; reject truncated

## 03 — seq gaps → need-more; never invent payload
- [ ] 03-01 Contiguous seq → append payload
- [ ] 03-02 Seq gap → NeedMore; no invent

## 04 — parse request-line/headers without mutating original bytes
- [ ] 04-01 Request-line parse (borrow)
- [ ] 04-02 Header name/value slices

## 05 — port + signature → protocol enum
- [ ] 05-01 Well-known port → Proto
- [ ] 05-02 Payload signature → Proto

## 06 — defensive pattern/id match on slices (IDS-like)
- [ ] 06-01 Substring pattern on slice
- [ ] 06-02 First matching rule id

## 07 — edit Host on a copy; preserve unmentioned fields
- [ ] 07-01 Rewrite Host on copy
- [ ] 07-02 Unmentioned headers preserved

## 08 — repair IPv4/TCP checksums after rewrite
- [ ] 08-01 IPv4 header checksum
- [ ] 08-02 TCP checksum with pseudo-header

## 09 — TLS record header only; no plaintext without key
- [ ] 09-01 5-byte TLS record header
- [ ] 09-02 Refuse plaintext without key

## 10 — AUTHORIZED LAB KEY ONLY — decrypt synthetic app-data fixture
- [ ] 10-01 AUTHORIZED LAB KEY fixture gate
- [ ] 10-02 Decrypt synthetic app-data

## 11 — AEAD seal with key id; tag verify on open
- [ ] 11-01 Seal plaintext + key_id
- [ ] 11-02 Open with tag verify

## 12 — SNI/dest → decrypt permitted? (policy gate)
- [ ] 12-01 SNI decrypt allowlist
- [ ] 12-02 Dest + SNI combined gate

## 13 — pipeline stage borrows input slices
- [ ] 13-01 Single stage borrows frame
- [ ] 13-02 Chained borrow stages

## 14 — explicit drop-reason counters under backpressure
- [ ] 14-01 DropReason taxonomy
- [ ] 14-02 Per-reason counter increments

## 15 — max PDU; reject policy (never silent truncate)
- [ ] 15-01 Max PDU length gate
- [ ] 15-02 Reject oversize; do not truncate

## 16 — goldens + lossless accept-path conformance gate
- [ ] 16-01 Golden frame lossless accept
- [ ] 16-02 Conformance checklist gate
