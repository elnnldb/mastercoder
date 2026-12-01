# 07 — ASN.1 DER strict

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## DER = canonical subset of BER

**Distinguished Encoding Rules** (DER) are defined in **ITU-T X.690** as restrictions on BER so that each abstract value has **exactly one** encoding (for the types/constraints DER covers).

That uniqueness is not academic: **digital signatures hash octets**. If the same X.509 `tbsCertificate` can be BER-encoded two ways, two hashes appear and verification becomes implementation-dependent. **RFC 5280** therefore requires DER for certificates and CRLs; CMS / PKCS structures follow the same discipline.

| Concern | BER | DER |
|---------|-----|-----|
| Length | Short, long, or indefinite | **Definite only**; **shortest** form |
| Constructed strings | BIT/OCTET STRING may be fragmented | **Primitive** only |
| BOOLEAN | Any non-zero = TRUE | Contents **must** be `0x00` or `0xFF` |
| INTEGER | Sign-preserving padding allowed | **Minimal** two's-complement octets |
| BIT STRING | Unused bits / fragmentation flexible | Unused-bits octet + trailing bits **zero**; primitive |
| SET OF | Any order | Components sorted by **DER encoding** of each |

CER is the other X.690 “canonical” profile (often indefinite for constructed, chunked strings). PKI chose DER, not CER. See modules 17–18 for the family map.

## Rules that matter for signatures

### 1. Definite length only

Length octet `0x80` (indefinite) is **illegal** in DER. Strict parsers fail closed — do not “fall through” to a BER indefinite walker when validating signed structures.

### 2. Shortest length form

- Length 0–127 → **exactly** one short-form octet.  
- Longer → long form with the **minimum** number of length octets; **no** leading `0x00` in the length value.  

Example reject: `81 05` for length 5 (should be `05`).

### 3. INTEGER minimal octets (X.690)

Contents are two's-complement big-endian with these constraints:

- The first 9 bits must not be all `0` or all `1` (except for the value 0, which is a single `0x00`).  
- Practically: reject unnecessary leading `0x00` when the next bit is 0; reject unnecessary leading `0xFF` when the next bit is 1.

Examples: `02 01 00` for zero OK; `02 02 00 01` for integer 1 **not** DER (use `02 01 01`).

### 4. BOOLEAN

- FALSE → `01 01 00`  
- TRUE → `01 01 FF`  

BER `01 01 01` is TRUE but **not** DER.

### 5. BIT STRING unused bits

First contents octet = number of unused bits in the last octet (0–7). DER requires unused bits to be **zero**. Wrong padding → different digest → bogus signature mismatch or accept/reject divergence across libraries.

### 6. SET OF sorting

Encode each element in DER, then sort the encodings as **unsigned octet strings** (lexicographic) before concatenating into the SET OF contents. Out-of-order SET OF is valid BER, invalid DER.

## Why this module exists

Teaching DER as “just TLV” is wrong. DER is **policy on top of BER TLV**. Labs here enforce the gates you need before trusting a hash over ASN.1: reject indefinite, enforce shortest length, check INTEGER minimal form, and optionally verify SET OF order.

## Diagram

```text
  bytes
    │ framing (len / delim)
    ▼
  tokens / fields
    │ schema / types
    ▼
  values  (reject on truncate / overflow)
```

## Labs

- `lab_07_01_reject_indefinite` — DER gate: indefinite length → error
- `lab_07_02_der_length_form` — Shortest definite length only
- `lab_07_03_integer_minimal` — INTEGER contents minimal-octet check
- `lab_07_04_set_of_sorted` — Verify SET OF child encodings are sorted

## Do This

1. Read this lesson; list three BER encodings of INTEGER 1 that DER forbids.
2. Run green: `cargo test -p m07_asn1_der_strict` or `make lab 07`
3. Study implementations + comments; connect each reject path to an X.690 / RFC 5280 reason.
4. Wipe function bodies (keep signatures + tests).
5. Reimplement blind until green; teach aloud why signatures need uniqueness.
6. 48h later: HARD MODE redo.

## Common Mistakes

- Accepting indefinite length “because BER allows it” inside a DER validator.
- Checking only short-vs-long form but allowing leading zero length octets.
- Treating any non-zero BOOLEAN as DER-TRUE.
- Sorting SET OF by tag number alone instead of by full DER encoding of each component.
- Forgetting INTEGER `0` is still one octet `0x00`.

## Extra Credit / Hard Mode

Wipe all labs. Rebuild. Then take a real (tiny) self-signed cert TBS from a fixture, mutate length to non-shortest form, and show a digest mismatch — without needing a full X.509 stack.

## Standards

- **PRIMARY:** [ITU-T X.690](https://www.itu.int/rec/T-REC-X.690) DER clauses; [RFC 5280](https://datatracker.ietf.org/doc/html/rfc5280) (X.509 / PKIX DER requirement)
- **Related:** X.680 (types); [ASN1_ENCODING.md](../ASN1_ENCODING.md); module 06 (BER TLV floor)
- See also track [REFERENCES.md](../REFERENCES.md)
