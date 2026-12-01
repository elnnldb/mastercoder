# Hardcore programmer alignment — PKI + V2X PKI

Not “learn to forge certificates.” **Own PKI and V2X PKI as validate / fail-closed / revocation / policy systems** — trust anchors, X.509 TBS fields, SAN/EKU gates, chain building, name constraints, CRL/OCSP structures, lifecycle, CT SCTs, ITS enrollment vs authorization, 1609.2 / ETSI cert sketches, PSE opaque batches, MA report catalogs, SCMS roles, profile gates, trust-store pin + distrust.

## Ethics wall

| Allowed | Forbidden |
|---------|-----------|
| Trust-anchor pin + fail-closed validate | Private-key extraction |
| X.509 TBS / SAN / EKU as parseable data | CA compromise PoCs |
| Chain build leaf→inter→root + pathLen | Cert forgery attack kits |
| Permitted / excluded name constraints | Bypass path validation how-tos |
| CRL revoked-serial + thisUpdate structs | Fake-revocation for abuse |
| OCSP CertID + good/revoked/unknown | OCSP stapling attack recipes |
| Lifecycle enroll → renew → revoke SM | Unauthorized enrollment attacks |
| SCT fields as data completeness gates | CT log poisoning attacks |
| ITS station + enrollment vs authz certs | V2X misbehavior attack recipes |
| 1609.2 / ETSI cert field catalogs | Deanonymize PSE / linkage attacks |
| PSE batch issue + opaque linkage seed ids | Misbehavior-report forgery kits |
| SCMS RA/CA/PCA/LA role map | Role-impersonation cookbooks |
| keyUsage + EKU + validity profile gates | Skip-policy “just trust it” |
| Trust-store version pin + emergency distrust | Silent root swap without pin |

## How the pieces fit

```
00 Mindset ──► 01 X.509 TBS ──► 02 SAN/EKU ──► 03 Chain path ──► 04 Name constraints
        │
        └──── 05 CRL ──► 06 OCSP ──► 07 Lifecycle ──► 08 CT SCT
                              │
         09 V2X mindset ──► 10 1609.2 ──► 11 ETSI ITS
                              │
         12 PSE batch ──► 13 MA/CRL ──► 14 SCMS roles
                              │
         15 Policy profile ──► 16 Trust-store ops
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| Trust & fail-closed | 00, 16 | Pin anchors; distrust gate |
| X.509 parse / policy | 01–04, 15 | TBS + SAN/EKU + path + NC |
| Revocation | 05–06 | CRL list + OCSP status |
| Lifecycle / CT | 07–08 | SM + SCT completeness |
| V2X PKI | 09–14 | Enrollment vs authz; roles; opaque PSE |
| Delivery | 15–16 | Profile + trust-store pin |

## Tooling

| Command | Purpose |
|---------|---------|
| `make lab 00-01` | Test one lab filter |
| `./scripts/run-lab.sh 00-01` | Same |
| `make test` / `cargo test --workspace --lib` | All modules |
| `make progress` | TRACK reminder |

## Capstones

See [`projects/README.md`](./projects/README.md).
