# Start here

Goal: **hardcore mastery** of **IAM / identity** — identity vs authentication vs
authorization, principal models, RBAC/ABAC, OAuth 2.0 / OIDC flows as state
machines, ID-token and JWT structure validation, API token + PAT lifecycle,
FIDO/WebAuthn ceremony *fields*, credential store + sign-count gates, MFA
step-up (ACR/amr), session binding, KYC verification states + document-check
*result enums*, BYOD posture gates, SAML/OIDC federation mapping, SCIM
provision/deprovision, and periodic access review — learn the hard way in Rust.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Ethics (read first)

This track is **DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY**.

**Never:** credential stuffing kits, token theft exploit PoCs, KYC evasion /
identity-fraud cookbooks, MFA bypass recipes, FIDO phishing-attack toolkits,
or production exploit tooling.

**Always:** least privilege, fail-closed decisions, claim/scope/audience
validation, token hash-at-rest + rotate/revoke, WebAuthn ceremony *as data*,
sign-count replay gates, ACR/amr step-up, PII minimization, device posture
gates, federation audience restrict, SCIM lifecycle, orphan-principal access
review. Host-testable sketches — **no real IdP or FIDO hardware required**.

Companion: [`../crypto/`](../crypto/), [`../pki-v2x/`](../pki-v2x/),
[`../secrets-hsm/`](../secrets-hsm/), [`../../networks/api-gateway/`](../../networks/api-gateway/)
(JWT gate sketch).

## Session 1

```bash
cd mastercoder/security/iam-identity
make lab 00-01
# or: cargo test -p m00_iam_mindset --lib
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-iam-mindset/LESSON.md`
3. Study and re-type `00-01` / next lab
4. Mark `progress/TRACK.md` only when you can teach it

## Path

```
00–04   mindset → principals → RBAC/ABAC → OAuth flows → OIDC claims
05–09   JWT structure → API tokens → PAT scopes → WebAuthn → credential store
10–14   MFA step-up → session bind → KYC states → doc check → BYOD posture
15–17   federation map → SCIM lifecycle → access review
projects/  proof
```

## Next action

Open `00-iam-mindset/src/lab_00_01_identity_authn_authz.rs`, run `make lab 00-01`, blank and rebuild.
