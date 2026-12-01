# 17 — ASN.1 encoding rules map

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Family tree

```
ASN.1 abstract types (ITU-T X.680)
        │
        ├── TLV family (X.690)
        │     ├── BER  — flexible Basic Encoding Rules
        │     ├── CER  — Canonical (BER-shaped; often indefinite constructed)
        │     └── DER  — Distinguished (canonical subset of BER; PKI default)
        │
        ├── Packed family (X.691)
        │     ├── PER  (ALIGNED)
        │     └── UPER (UNALIGNED)
        │
        ├── Octet family (X.696)
        │     ├── OER  — Octet Encoding Rules
        │     └── COER — Canonical OER
        │
        └── Text / JSON families
              ├── XER  (X.693) — XML Encoding Rules
              └── JER  (X.697) — JSON Encoding Rules
```

**Key idea:** the schema (types, constraints, tags) is shared; the **encoding rule** decides density, uniqueness, and tooling. Choosing wrong (e.g. BER for signed TBS, or DER for bandwidth-tight radio) is a design bug.

## Uniqueness vs flexibility

| Goal | Prefer |
|------|--------|
| Bit-identical encodings for hashing / signatures | **DER** or **COER** (or CER where specified) |
| Compact over constrained radio / 3GPP | **PER / UPER** |
| Octet-aligned, simpler than PER, still compact | **OER / COER** (ITS / V2X often COER) |
| Human debug / interop dumps | **XER** or **JER** |
| Legacy / maximum encoder freedom | **BER** |

DER and COER both chase **deterministic** octets, but they are not the same wire format: DER is restricted BER-TLV; COER is restricted OER (no TLV tags in the same way; length/presence differ).

## Standards map (memorize the REC numbers)

| Rule | ITU-T | Notes |
|------|-------|-------|
| BER / CER / DER | **X.690** | TLV; CER/DER canonical profiles |
| PER / UPER | **X.691** | Packed; aligned vs unaligned |
| XER | **X.693** | XML |
| OER / COER | **X.696** | Octet Encoding Rules |
| JER | **X.697** | JSON |

Industry context (not substitutes for ITU text): X.509/CMS → DER; many 3GPP ASN.1 codecs → PER/UPER; IEEE 1609 / ISO ITS stacks → COER commonly.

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

- `lab_17_01_rules_catalog` — Catalog BER/CER/DER/PER/UPER/OER/COER/XER/JER as data
- `lab_17_02_pick_rule` — Map use-cases (PKI, 3GPP, ITS/V2X, debug) to a rule

## Do This

1. Read this lesson; draw the family tree from memory.
2. Run green: `cargo test -p m17_asn1_encoding_rules_map` or `make lab 17`
3. Study catalog fields (ITU doc, uniqueness, typical use).
4. Wipe bodies; rebuild blind; explain why PKI ≠ PER.
5. 48h HARD MODE redo.

## Common Mistakes

- Saying “ASN.1 encoding” without naming the rule set.
- Equating DER uniqueness with COER uniqueness (same *goal*, different *format*).
- Using XER/JER in production hot paths without size/CPU budget.
- Assuming CER is what OpenSSL/X.509 use (they use DER).

## Extra Credit / Hard Mode

Extend the catalog with a `signed_payload: bool` field and assert only DER/COER/CER are allowed when true (teaching policy, not a full product matrix).

## Standards

- **PRIMARY:** ITU-T [X.690](https://www.itu.int/rec/T-REC-X.690), [X.691](https://www.itu.int/rec/T-REC-X.691), [X.693](https://www.itu.int/rec/T-REC-X.693), [X.696](https://www.itu.int/rec/T-REC-X.696), [X.697](https://www.itu.int/rec/T-REC-X.697)
- **Related:** [ASN1_ENCODING.md](../ASN1_ENCODING.md); modules 06–07, 18–20
- See also track [REFERENCES.md](../REFERENCES.md)
