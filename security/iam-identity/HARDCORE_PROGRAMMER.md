# Hardcore programmer alignment — IAM / identity

Not “click Okta Admin.” **Own identity as gates / validate / fail-closed /
lifecycle systems** — principals, RBAC/ABAC, OAuth/OIDC state machines, JWT
claim validation, API token + PAT lifecycle, FIDO ceremony fields, MFA
step-up, sessions, KYC states, BYOD posture, federation, SCIM, access review.

## Ethics wall

| Allowed | Forbidden |
|---------|-----------|
| Identity vs authn vs authz; least privilege | Credential stuffing kits |
| Fail-closed validate on missing checks | Soft-fail “warn and continue” as design |
| Principal structs (user/service/device) | Impersonation attack cookbooks |
| RBAC role allow + ABAC predicates | Privilege-escalation exploit PoCs |
| OAuth flows as defensive state machines | OAuth phishing / token theft recipes |
| OIDC iss/aud/exp/sub validate | ID-token forgery kits |
| JWT structure + alg allowlist | `alg=none` abuse / JWT attack kits |
| Token issue / hash-at-rest / rotate / revoke | Token theft exploit PoCs |
| PAT scope ∩ resource gate | Scope-bypass attack how-tos |
| WebAuthn ceremony *fields as data* | FIDO phishing / bypass toolkits |
| Cred store + sign-count replay gate | Authenticator clone attack recipes |
| ACR/amr step-up policy | MFA bypass cookbooks |
| Session entropy + binding flags | Session fixation attack kits |
| KYC collect→review→verified SM + PII min | KYC evasion / fraud cookbooks |
| Doc check *result enums* (pass/fail/review) | Biometric spoofing attack guides |
| BYOD enrolled/managed/compliant gates | MDM bypass / jailbreak exploit kits |
| SAML/OIDC NameID map + audience restrict | Federation assertion forgery kits |
| SCIM create/patch/delete lifecycle | Unauthorized provisioning attacks |
| Periodic access review + orphan gate | Skip-review “just keep access” |

## How the pieces fit

```
00 Mindset ──► 01 Principals ──► 02 RBAC/ABAC ──► 03 OAuth flows ──► 04 OIDC claims
        │
        └──── 05 JWT ──► 06 API tokens ──► 07 PAT scopes
                              │
         08 WebAuthn ──► 09 Cred store ──► 10 MFA step-up ──► 11 Session bind
                              │
         12 KYC states ──► 13 Doc check ──► 14 BYOD posture
                              │
         15 Federation ──► 16 SCIM ──► 17 Access review
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| Mindset / principals | 00–01 | Authn ≠ authz; typed principals |
| Policy | 02, 07, 10 | RBAC/ABAC; scope∩resource; ACR/amr |
| Federation protocols | 03–05, 15 | OAuth SM; OIDC/JWT claims; NameID map |
| Token lifecycle | 06–07 | Hash-at-rest; rotate/revoke; scopes |
| Authenticators | 08–09, 11 | Ceremony fields; sign-count; bind |
| Assurance / KYC / BYOD | 12–14 | States; result enums; posture |
| Delivery | 16–17 | SCIM lifecycle; orphan review |

## Tooling

| Command | Purpose |
|---------|---------|
| `make lab 00-01` | Test one lab filter |
| `./scripts/run-lab.sh 00-01` | Same |
| `make test` / `cargo test --workspace --lib` | All modules |
| `make progress` | TRACK reminder |

## Capstones

See [`projects/README.md`](./projects/README.md).
