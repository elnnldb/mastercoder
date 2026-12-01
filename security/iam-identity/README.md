# IAM / Identity — hardcore **defensive gates / validate / fail-closed**

Become expert at **identity and access management** in Rust: identity vs
authentication vs authorization, least privilege + fail-closed, user/service/
device principals, RBAC allow + ABAC attribute predicates, OAuth 2.0 flows as
state machines (auth code / client credentials / device), OIDC ID-token
iss/aud/exp/sub validation, JWT structure + alg allowlist, API token
issue/hash-at-rest/rotate/revoke, PAT scope ∩ resource gates, FIDO/WebAuthn
ceremony *fields*, credential-id → public-key store + sign-count replay gate,
MFA step-up (ACR/amr), session entropy + binding flags, KYC collect→review→
verified/rejected with PII minimization, document-check *result enums*, BYOD
enrolled/managed/compliant posture, SAML/OIDC NameID/sub mapping + audience
restrict, SCIM create/patch/delete, and periodic access review / orphan
principal gates — all host-runnable (`cargo test --workspace --lib`).
**No real IdP or FIDO hardware required.**

## Ethics

**DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY.** This track
never includes credential stuffing, token theft exploit PoCs, KYC evasion /
fraud cookbooks, or MFA bypass recipes.

Content is **correct identity operation**: model principals, enforce
policies, validate claims, lifecycle tokens and credentials, gate posture and
assurance levels, provision/deprovision cleanly, review access.

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

Companion: [`../crypto/`](../crypto/), [`../api-oauth-jwt/`](../api-oauth-jwt/), [`../pki-v2x/`](../pki-v2x/),
[`../secrets-hsm/`](../secrets-hsm/),
[`../../networks/api-gateway/`](../../networks/api-gateway/).

```bash
cd mastercoder/security/iam-identity
make lab 00-01
cargo test --workspace --lib
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [IAM mindset](./00-iam-mindset/) | Identity vs authn vs authz; least privilege; fail-closed |
| 01 | [Principal / subject](./01-principal-subject-model/) | User / service / device principal structs |
| 02 | [RBAC / ABAC](./02-rbac-abac-policy/) | Role allow + attribute predicate |
| 03 | [OAuth 2.0 flows](./03-oauth2-flows-catalog/) | Auth code / client creds / device SMs |
| 04 | [OIDC ID-token](./04-oidc-id-token-claims/) | iss / aud / exp / sub validate |
| 05 | [JWT structure](./05-jwt-structure-validate/) | Parts + alg allowlist (+ optional HMAC sketch) |
| 06 | [API token lifecycle](./06-api-token-lifecycle/) | Issue / hash-at-rest / rotate / revoke |
| 07 | [PAT scoped tokens](./07-pat-scoped-tokens/) | Scope ∩ resource gate |
| 08 | [WebAuthn ceremony](./08-fido-webauthn-ceremony-sketch/) | Challenge → attestation/assertion fields |
| 09 | [FIDO credential store](./09-fido-credential-store/) | Cred id → pubkey; sign-count gate |
| 10 | [MFA step-up](./10-mfa-step-up-policy/) | ACR / amr requirements per action |
| 11 | [Session binding](./11-session-cookie-binding/) | Session entropy + binding flags |
| 12 | [KYC states](./12-kyc-verification-states/) | Collect → review → verified/rejected |
| 13 | [KYC document check](./13-kyc-document-check-sketch/) | Doc type + expiry + face-match result enum |
| 14 | [BYOD posture](./14-byod-device-trust/) | Enrolled / managed / compliant gates |
| 15 | [Federation map](./15-federation-saml-oidc-map/) | NameID/sub + audience restrict |
| 16 | [SCIM lifecycle](./16-scim-provision-deprovision/) | Create / patch / delete |
| 17 | [Access review](./17-delivery-access-review/) | Periodic review + orphan principal gate |

## Rules

- Defensive / gates / validate / fail-closed / lifecycle only.
- Host-testable sketches — no live IdP or authenticator hardware.
- WebAuthn / KYC / BYOD are **structures and result enums**, not attack kits.
- Standards names are anchors, not product lock-in.
