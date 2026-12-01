# Standards & references — PKI + V2X PKI

| Module | Standard / doc | Notes |
|--------|----------------|-------|
| `00-pki-mindset` | **RFC 5280**; **NIST SP 800-57** | Trust anchors; fail-closed |
| `01-x509-tbs-fields-sketch` | **RFC 5280** §4 TBSCertificate | Version/serial/issuer/subject/validity |
| `02-san-eku-extensions` | **RFC 5280** SAN / EKU | DNS/URI; serverAuth/clientAuth |
| `03-chain-build-path` | **RFC 5280** path validation | Leaf→inter→root; pathLenConstraint |
| `04-name-constraints-policy` | **RFC 5280** nameConstraints | Permitted / excluded |
| `05-crl-parse-sketch` | **RFC 5280** CRL | RevokedCertificates + thisUpdate |
| `06-ocsp-request-response-sketch` | **RFC 6960** OCSP | CertID; good/revoked/unknown |
| `07-cert-lifecycle-enroll-renew-revoke` | NIST SP 800-57; industry CA ops | Enroll / renew / revoke SM |
| `08-ct-sct-sketch` | **RFC 6962** Certificate Transparency | SCT fields as data |
| `09-v2x-pki-mindset` | IEEE 1609.2; ETSI ITS concepts | Station; enroll vs authz |
| `10-ieee-1609-2-cert-sketch` | **IEEE 1609.2** | Certificate / ToBeSignedCertificate |
| `11-etsi-its-cert-sketch` | **ETSI TS 103 097**; **ETSI TS 102 941** | Enrollment / authorization |
| `12-v2x-pseudonym-batch` | CAMP/SCMS; ETSI 102 941 concepts | PSE batch; opaque linkage |
| `13-v2x-crl-misbehavior-authority` | SCMS MA / CRL concepts (industry) | Report + CRL structures |
| `14-scms-roles-raca-pca` | **CAMP/SCMS** roles (industry) | RA / CA / PCA / LA |
| `15-policy-profile-validate` | RFC 5280 keyUsage / EKU / validity | Profile gate |
| `16-delivery-trust-store-ops` | NIST SP 800-57; industry trust stores | Version pin; emergency distrust |

Primary anchors: **RFC 5280**, **RFC 6960**, **RFC 6962**, **NIST SP 800-57**,
**IEEE 1609.2**, **ETSI TS 103 097**, **ETSI TS 102 941**,
**CAMP/SCMS concepts** (industry pattern, not product lock-in).
