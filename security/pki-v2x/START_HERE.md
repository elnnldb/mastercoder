# Start here

Goal: **hardcore mastery** of **PKI + V2X PKI** — trust anchors, fail-closed validate, X.509 TBS fields, SAN/EKU gates, chain building + path length, name constraints, CRL/OCSP structures, cert lifecycle, Certificate Transparency SCTs, ITS station enrollment vs authorization, IEEE 1609.2 / ETSI ITS cert sketches, pseudonym batch opaque ids, misbehavior-authority report catalogs, SCMS roles, profile policy gates, and trust-store pin + emergency distrust — learn the hard way in Rust.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Ethics (read first)

This track is **DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY**.

**Never:** private-key extraction, CA compromise PoCs, certificate forgery attack kits, V2X misbehavior / deanonymization attack recipes, or production exploit tooling.

**Always:** trust-anchor pin, fail-closed validation, revocation (CRL/OCSP) as structure + policy gates, name constraints, path-length limits, profile (keyUsage/EKU/validity) gates, SCMS role catalogs, PSE linkage as opaque ids, emergency distrust. Host-testable sketches with **synthetic DER/hex fixtures** — **no live CA or roadside units required**.

Companion: [`../crypto/`](../crypto/), [`../secrets-hsm/`](../secrets-hsm/), [`../../networks/wireless/`](../../networks/wireless/).

## Session 1

```bash
cd mastercoder/security/pki-v2x
make lab 00-01
# or: cargo test -p m00_pki_mindset --lib
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-pki-mindset/LESSON.md`
3. Study and re-type `00-01` / next lab
4. Mark `progress/TRACK.md` only when you can teach it

## Path

```
00–04   mindset → X.509 TBS → SAN/EKU → chain path → name constraints
05–08   CRL → OCSP → lifecycle → CT SCT
09–14   V2X mindset → 1609.2 → ETSI ITS → PSE batch → MA/CRL → SCMS roles
15–16   policy profile → trust-store pin / emergency distrust
projects/  proof
```

## Next action

Open `00-pki-mindset/src/lab_00_01_trust_anchor.rs`, run `make lab 00-01`, blank and rebuild.
