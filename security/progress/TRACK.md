# Progress tracker

Mark `[x]` when green (`cargo test`) **and** you can explain without looking.


## 00 — Threat modeling
- [ ] 00-01 STRIDE asset inventory
- [ ] 00-02 DFD trust-boundary edges

## 01 — Secure SDL
- [ ] 01-01 Security gate checklist
- [ ] 01-02 Finding severity score

## 02 — Input validation / injection defense
- [ ] 02-01 Parameterized query defense
- [ ] 02-02 Command-arg allowlist defense

## 03 — Authn / authz / sessions
- [ ] 03-01 Timing-safe password verify
- [ ] 03-02 RBAC + session gate

## 04 — Secrets management
- [ ] 04-01 Secret redaction
- [ ] 04-02 Env secret load (no leak)

## 05 — Memory-safe patterns
- [ ] 05-01 Bounded buffer copy
- [ ] 05-02 Zeroize secret buffer

## 06 — Supply chain / SBOM
- [ ] 06-01 SBOM component parse
- [ ] 06-02 License + CVE gate

## 07 — Network / TLS hardening
- [ ] 07-01 TLS version/cipher policy
- [ ] 07-02 Hostname verify sketch

## 08 — Network segmentation / ACL
- [ ] 08-01 ACL allow/deny evaluate
- [ ] 08-02 Zone communication matrix

## 09 — DDoS / rate-limit defense
- [ ] 09-01 Token-bucket rate limit
- [ ] 09-02 Per-IP throttle

## 10 — Data classification
- [ ] 10-01 Classify data labels
- [ ] 10-02 Handling rules by class

## 11 — Encryption at rest / transit
- [ ] 11-01 At-rest envelope seal sketch
- [ ] 11-02 Transit TLS required gate

## 12 — Privacy / PII minimization
- [ ] 12-01 Mask PII fields
- [ ] 12-02 Retention window gate

## 13 — Logging / redaction / audit
- [ ] 13-01 Log line redaction
- [ ] 13-02 Immutable audit event

## 14 — XP security tests
- [ ] 14-01 Authz deny-by-default property
- [ ] 14-02 Reject malformed inputs

## 15 — Incident response sketch
- [ ] 15-01 Incident severity triage
- [ ] 15-02 Containment step order

## 16 — Compliance controls map
- [ ] 16-01 Control → evidence map
- [ ] 16-02 Compliance gap report

## 17 — Secure release delivery
- [ ] 17-01 Secure release checklist
- [ ] 17-02 Release artifact checksum

## Capstones
- [ ] threat-model-lite
- [ ] secure-login-sketch
- [ ] acl-rate-limit-gateway
- [ ] sbom-release-gate
- [ ] pii-redaction-pipeline
- [ ] ir-runbook-checklist
