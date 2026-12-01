# Standards & references — Secrets / HSM / Secure Element

| Module | Standard / doc | Notes |
|--------|----------------|-------|
| `00-secrets-mindset` | **NIST SP 800-57** (key mgmt concepts) | Secret vs key vs cert; never log |
| `01-secret-store-kv` | Vault-style KV (industry); NIST 800-57 | Path → versioned secret |
| `02-lease-ttl-renew` | Vault lease/TTL (industry) | Expire / renew gate |
| `03-dynamic-credentials-sketch` | Vault dynamic secrets (industry) | Short-lived issue + revoke |
| `04-access-policy-acl` | Vault ACL / IAM policy concepts | Identity → path capability |
| `05-transit-encrypt-envelope` | Vault transit (industry); **RFC 7516** JWE high-level | Envelope via key id |
| `06-transit-sign-verify-sketch` | Vault transit sign (industry); NIST 800-57 | Sign/verify request structs |
| `07-hsm-pkcs11-session` | **PKCS#11** | Open / login / find-key mental model |
| `08-hsm-key-attributes` | **PKCS#11**; **FIPS 140-3** high-level | Sensitive / extractable flags |
| `09-hsm-wrap-unwrap` | **PKCS#11** wrap; RFC 7516 high-level | Opaque wrap blob |
| `10-secure-element-apdu-sketch` | **GlobalPlatform** SE / ISO 7816 concepts | SELECT / VERIFY APDU framing |
| `11-se-key-slots-lifecycle` | GlobalPlatform SE; NIST 800-57 | Generate / use / retire |
| `12-attestation-evidence-sketch` | Attestation / TPM-like evidence (industry) | Quote / measure fields as data |
| `13-rotation-dual-write` | **NIST SP 800-57** rotation | Old+new active window |
| `14-break-glass-audit` | Break-glass / privileged access (industry) | Emergency + mandatory audit |
| `15-delivery-secret-zeroize` | Secure memory hygiene; CI secret scanning | Zeroize-on-drop + scan gate |
| `16-dual-reader-brownout` | **NIST SP 800-57** rotation | Dual-write + stale reader revoke |

Primary anchors: **NIST SP 800-57**, **PKCS#11**, **GlobalPlatform SE concepts**,
**HashiCorp Vault concepts** (industry pattern, not product lock-in),
**RFC 7516 JWE** (high-level), **FIPS 140-3** (high-level).
