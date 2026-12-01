# Standards & references — IAM / identity

| Module | Standard / doc | Notes |
|--------|----------------|-------|
| `00-iam-mindset` | **NIST SP 800-63**; least-privilege industry practice | Identity vs authn vs authz; fail-closed |
| `01-principal-subject-model` | NIST SP 800-63; IAM industry practice | User / service / device principals |
| `02-rbac-abac-policy` | NIST RBAC; ABAC industry (XACML concepts) | Role allow + attribute predicate |
| `03-oauth2-flows-catalog` | **RFC 6749** OAuth 2.0 | Auth code / client creds / device as SM |
| `04-oidc-id-token-claims` | **OpenID Connect Core** | iss / aud / exp / sub |
| `05-jwt-structure-validate` | **RFC 7519** JWT; **RFC 7515** JWS (high-level) | Parts + alg allowlist |
| `06-api-token-lifecycle` | **RFC 6750** Bearer; **RFC 7662** introspection (high-level) | Issue / hash / rotate / revoke |
| `07-pat-scoped-tokens` | OAuth scopes (RFC 6749); industry PAT practice | Scope ∩ resource |
| `08-fido-webauthn-ceremony-sketch` | **W3C WebAuthn**; **FIDO2** | Challenge → attestation/assertion fields |
| `09-fido-credential-store` | W3C WebAuthn signCount | Cred map + replay gate |
| `10-mfa-step-up-policy` | **NIST SP 800-63** AAL; OIDC ACR/amr | Step-up per action |
| `11-session-cookie-binding` | Session management industry; OWASP Session | Entropy + binding flags |
| `12-kyc-verification-states` | **NIST SP 800-63** IAL; eIDAS / KYC industry high-level | Collect → review → verified |
| `13-kyc-document-check-sketch` | KYC / identity-proofing industry high-level | Doc type + expiry + match result enum |
| `14-byod-device-trust` | MDM / BYOD posture industry | Enrolled / managed / compliant |
| `15-federation-saml-oidc-map` | **SAML 2.0** (OASIS); OIDC Core | NameID/sub + audience |
| `16-scim-provision-deprovision` | **RFC 7643** / **RFC 7644** SCIM 2.0 | Create / patch / delete |
| `17-delivery-access-review` | Access certification / IGA industry | Periodic review + orphan gate |

Primary anchors:

- **[RFC 6749](https://www.rfc-editor.org/rfc/rfc6749)** — OAuth 2.0
- **[RFC 6750](https://www.rfc-editor.org/rfc/rfc6750)** — Bearer Token Usage
- **[RFC 7519](https://www.rfc-editor.org/rfc/rfc7519)** — JSON Web Token (JWT)
- **[RFC 7662](https://www.rfc-editor.org/rfc/rfc7662)** — OAuth 2.0 Token Introspection
- **[OpenID Connect Core](https://openid.net/specs/openid-connect-core-1_0.html)** — ID Token claims
- **[W3C WebAuthn](https://www.w3.org/TR/webauthn-2/)** / **FIDO2** — authenticator ceremonies
- **[SAML 2.0](https://docs.oasis-open.org/security/saml/v2.0/)** (OASIS) — federation assertions
- **[RFC 7643](https://www.rfc-editor.org/rfc/rfc7643)** / **[RFC 7644](https://www.rfc-editor.org/rfc/rfc7644)** — SCIM 2.0
- **[NIST SP 800-63](https://pages.nist.gov/800-63-3/)** — IAL / AAL / FAL
- **eIDAS / KYC industry** (high-level identity proofing concepts)
- **MDM / BYOD posture** (industry device trust patterns — not product lock-in)
