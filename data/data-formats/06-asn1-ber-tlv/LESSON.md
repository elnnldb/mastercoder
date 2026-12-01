# 06 — ASN.1 BER TLV

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Types vs encoding rules

**ASN.1** (Abstract Syntax Notation One, **ITU-T X.680**) defines *abstract types*: INTEGER, BOOLEAN, OCTET STRING, SEQUENCE, SET, CHOICE, tagged types, etc. It does **not** by itself say how those values appear on the wire.

**Encoding rules** map abstract values to octets. For the classic TLV family that is **ITU-T X.690**:

| Rule | Role |
|------|------|
| **BER** | Basic Encoding Rules — flexible, multiple legal encodings for one value |
| **CER** | Canonical Encoding Rules — one preferred BER-shaped encoding (often indefinite for constructed) |
| **DER** | Distinguished Encoding Rules — *canonical subset of BER* for unique encodings (PKI, signatures) |

This module is **BER**: you must understand TLV, classes, primitive/constructed, and definite vs indefinite length before DER/CER make sense. Later modules cover DER strictness, CER, OER/COER, and PER.

## TLV: identifier / length / contents

Every BER value is a **TLV** triple:

1. **Identifier octets (tag)** — class, P/C bit, tag number  
2. **Length octets** — how many content octets follow (or “indefinite”)  
3. **Contents octets** — the value, or nested TLVs if constructed  

Mental model: `ID ‖ LEN ‖ CONTENTS`. Nested SEQUENCE/SET are just TLVs whose contents are more TLVs.

### Identifier octet (low-tag form)

For tag numbers 0–30, one octet:

```
  8 7 6 5 4 3 2 1
 ┌───┬─┬─────────┐
 │cls│C│ tag num │
 └───┴─┴─────────┘
```

- **Bits 8–7 — class**

  | Bits | Class | Typical use |
  |------|-------|-------------|
  | `00` | Universal | Types defined in X.680 (INTEGER=2, SEQUENCE=16, …) |
  | `01` | Application | Application-wide tags |
  | `10` | Context-specific | Tags scoped to a SEQUENCE/SET/CHOICE |
  | `11` | Private | Enterprise / private use |

- **Bit 6 — constructed (`C`)**  
  - `0` = **primitive** (contents are the value itself)  
  - `1` = **constructed** (contents are concatenated TLVs)

- **Bits 5–1 — tag number** (0–30). Tag ≥ 31 uses multi-octet “high-tag” form (`xxxxx11111` then base-128). Labs here stay on low-tag form.

Examples: `0x02` = universal primitive INTEGER; `0x30` = universal constructed SEQUENCE (tag 16); `0xA0` = context-specific constructed `[0]`.

### Length forms (X.690)

| Form | Encoding | Notes |
|------|----------|-------|
| **Short definite** | One octet `0xxxxxxx`, value 0–127 | Preferred when length ≤ 127 |
| **Long definite** | `1xxxxxxx` then N length octets | N = lower 7 bits; big-endian length |
| **Indefinite** | Single octet `0x80` | Contents end at **EOC** `00 00`; only legal for **constructed** |

BER allows all three (with constraints). DER forbids indefinite and requires shortest definite form — see module 07.

## Nested SEQUENCE / SET

- **SEQUENCE** (universal tag 16, constructed → wire `0x30`): ordered fields; walk contents left-to-right as TLVs.  
- **SET** (universal tag 17, constructed → wire `0x31`): unordered at the abstract level; BER may encode components in any order (another non-uniqueness source). DER sorts SET OF encodings.

A walker: parse outer TLV → if tag is SEQUENCE → repeatedly `parse_tlv` over `value` until empty (definite) or until EOC (indefinite).

## When BER allows non-unique encodings

Same abstract value, different legal BER octets — why PKI uses DER:

1. **Length form** — short vs padded long form (`05` vs `81 05`).  
2. **Indefinite vs definite** for constructed types.  
3. **BOOLEAN** — any non-zero is TRUE in BER; DER requires `0xFF`.  
4. **INTEGER** — leading `0x00` / `0xFF` padding allowed in BER if sign preserved; DER requires minimal octets.  
5. **BIT STRING / OCTET STRING** — may be primitive or constructed (fragmented); DER requires primitive (with unused-bits rules for BIT STRING).  
6. **SET / SET OF component order**.  
7. **Default values** — may be present or omitted depending on encoding choices / schema options.

If two BER encodings of the same cert TBS hash differently, signature verification breaks. That is why X.509 / CMS mandate DER (RFC 5280).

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

- `lab_06_01_parse_tlv` — Definite-form TLV parse (tag + length + value slice)
- `lab_06_02_nested_sequence` — Walk definite SEQUENCE children
- `lab_06_03_tag_class_decode` — Decode class / constructed / tag number from identifier
- `lab_06_04_indefinite_length_walk` — Walk indefinite constructed until EOC `00 00`

## Do This

1. Read this lesson; sketch a TLV on paper for `INTEGER 5` and `SEQUENCE { INT 1, INT 2 }`.
2. Run green: `cargo test -p m06_asn1_ber_tlv` or `make lab 06`
3. Study implementations + WHY comments line by line.
4. Wipe function bodies (keep signatures + tests).
5. Reimplement blind until green; explain aloud: class bits, P/C, definite vs indefinite.
6. 48h later: HARD MODE redo.

## Common Mistakes

- Confusing **ASN.1 type** (X.680) with **encoding rule** (X.690 BER/CER/DER).
- Treating indefinite length as always illegal (it is legal BER for constructed; illegal DER).
- Forgetting EOC is two zero octets `00 00`, not a zero-length value tag alone.
- Assuming SET order is stable under BER.
- Allocating from attacker-controlled lengths without caps (see module 15).

## Extra Credit / Hard Mode

Delete every lab body in this module. Rebuild from the test contracts only. Then encode the same INTEGER three BER ways (short length, long length, and — for a constructed wrapper — indefinite) and show they decode to the same abstract value.

## Standards

- **PRIMARY:** [ITU-T X.680](https://www.itu.int/rec/T-REC-X.680) (ASN.1 notation / types); [ITU-T X.690](https://www.itu.int/rec/T-REC-X.690) (BER, CER, DER)
- **Related:** [RFC 5280](https://datatracker.ietf.org/doc/html/rfc5280) (X.509 uses DER); track overview [ASN1_ENCODING.md](../ASN1_ENCODING.md)
- See also track [REFERENCES.md](../REFERENCES.md)
