# PKI + V2X PKI — hardcore **defensive validate / fail-closed**

Become expert at **classic PKI and vehicle-to-everything (V2X) PKI** in Rust:
trust anchors, fail-closed validate, X.509 TBS field sketches from synthetic
TLV, SAN DNS/URI + EKU serverAuth/clientAuth gates, leaf→inter→root chain
building with pathLen, permitted/excluded name constraints, CRL revoked-serial
+ thisUpdate, OCSP CertID + good/revoked/unknown, cert lifecycle state machine,
Certificate Transparency SCT fields, ITS station enrollment vs authorization,
IEEE 1609.2 / ETSI TS 103 097 / 102 941 cert sketches, PSE/authorization-ticket
batch with opaque linkage seeds, misbehavior-authority report catalogs, SCMS
RA/CA/PCA/LA roles, profile (keyUsage/EKU/validity) gates, and trust-store
version pin + emergency distrust — all host-runnable
(`cargo test --workspace --lib`). **No live CA or RSU required.**

## Ethics

**DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY.** This track never includes
private-key extraction, CA compromise PoCs, certificate forgery attack kits,
or V2X misbehavior / deanonymization recipes.

Content is **correct PKI operation**: pin trust, build paths, enforce
extensions and constraints, check revocation structures, gate profiles, catalog
V2X roles and cert types as data.

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

Companion: [`../crypto/`](../crypto/), [`../v2x-crypto/`](../v2x-crypto/), [`../secrets-hsm/`](../secrets-hsm/),
[`../../networks/wireless/`](../../networks/wireless/).

```bash
cd mastercoder/security/pki-v2x
make lab 00-01
cargo test --workspace --lib
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [PKI mindset](./00-pki-mindset/) | Trust anchors; fail-closed validate |
| 01 | [X.509 TBS fields](./01-x509-tbs-fields-sketch/) | Version/serial/issuer/subject/validity + TLV |
| 02 | [SAN / EKU](./02-san-eku-extensions/) | SAN DNS/URI; EKU auth gates |
| 03 | [Chain build path](./03-chain-build-path/) | Leaf→inter→root; max pathLen |
| 04 | [Name constraints](./04-name-constraints-policy/) | Permitted / excluded subtree |
| 05 | [CRL parse](./05-crl-parse-sketch/) | Revoked serials + thisUpdate |
| 06 | [OCSP sketch](./06-ocsp-request-response-sketch/) | CertID + good/revoked/unknown |
| 07 | [Cert lifecycle](./07-cert-lifecycle-enroll-renew-revoke/) | Enroll → renew → revoke SM |
| 08 | [CT SCT](./08-ct-sct-sketch/) | SCT fields as data |
| 09 | [V2X PKI mindset](./09-v2x-pki-mindset/) | ITS station; enroll vs authz |
| 10 | [IEEE 1609.2](./10-ieee-1609-2-cert-sketch/) | Cert type / ToBeSigned fields |
| 11 | [ETSI ITS](./11-etsi-its-cert-sketch/) | TS 103 097 / 102 941 concepts |
| 12 | [PSE batch](./12-v2x-pseudonym-batch/) | Batch issue + opaque linkage |
| 13 | [CRL / MA](./13-v2x-crl-misbehavior-authority/) | CRL + MA report structure |
| 14 | [SCMS roles](./14-scms-roles-raca-pca/) | RA / CA / PCA / LA catalog |
| 15 | [Policy profile](./15-policy-profile-validate/) | keyUsage + EKU + validity |
| 16 | [Trust-store ops](./16-delivery-trust-store-ops/) | Version pin + emergency distrust |

## Rules

- Defensive / validate / fail-closed only; no forgery or compromise.
- Host-testable sketches — synthetic DER/hex fixtures only.
- V2X PSE linkage seeds are opaque ids — no deanonymize attacks.
- Standards names are anchors, not product lock-in.
