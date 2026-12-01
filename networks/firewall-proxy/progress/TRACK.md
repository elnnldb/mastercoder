# Progress tracker

Mark `[x]` when green **and** you can explain without looking.

## 00 — perimeter vs host vs app; fail-closed
- [ ] 00-01 Perimeter vs host vs app roles
- [ ] 00-02 Fail-closed default-deny gate

## 01 — src/dst IP/port/proto ACL match
- [ ] 01-01 Five-tuple packet meta
- [ ] 01-02 ACL criteria match

## 02 — first-match + default deny
- [ ] 02-01 First-match ACL evaluation
- [ ] 02-02 Default deny when no match

## 03 — NEW/ESTABLISHED/RELATED table
- [ ] 03-01 Conntrack NEW/ESTABLISHED/RELATED
- [ ] 03-02 Stateful table lookup/insert

## 04 — rewrite tables
- [ ] 04-01 SNAT source rewrite
- [ ] 04-02 DNAT destination rewrite

## 05 — trust/untrust/dmz matrix
- [ ] 05-01 Trust/untrust/DMZ matrix
- [ ] 05-02 Zone-pair policy lookup

## 06 — HTTP method/path allowlist
- [ ] 06-01 HTTP method allowlist
- [ ] 06-02 HTTP path allowlist

## 07 — CONNECT + absolute-URI routing sketch
- [ ] 07-01 CONNECT routing sketch
- [ ] 07-02 Absolute-URI forward routing

## 08 — host → upstream pool
- [ ] 08-01 Host → upstream map
- [ ] 08-02 Upstream pool pick

## 09 — SNI allowlist / cipher policy as data
- [ ] 09-01 SNI allowlist policy data
- [ ] 09-02 Cipher suite policy as data

## 10 — signature id match on synthetic request fields
- [ ] 10-01 WAF signature id match
- [ ] 10-02 Synthetic request field match

## 11 — ASIC/offload/throughput catalog
- [ ] 11-01 ASIC/offload capability catalog
- [ ] 11-02 Throughput capability compare

## 12 — active/standby health check gate
- [ ] 12-01 Health-check probe result
- [ ] 12-02 Active/standby failover gate

## 13 — normalize deny/allow events
- [ ] 13-01 Deny/allow flow event schema
- [ ] 13-02 Normalize flow log records

## 14 — YAML-like IR → rule table
- [ ] 14-01 Parse YAML-like policy IR
- [ ] 14-02 Compile IR into rule table

## 15 — change window + rollback gate
- [ ] 15-01 Change window gate
- [ ] 15-02 Rollback approval gate
