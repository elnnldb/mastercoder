# 19 — ASN.1 OER / COER

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Why this module matters

**Octet Encoding Rules (OER)** and **Canonical OER (COER)** are specified in **ITU-T X.696**. They are **not** BER-TLV. There is no universal “tag byte then length then value” for every field the way X.690 works.

Industry context: cooperative ITS / V2X stacks (e.g. **IEEE 1609** family, **ISO** ITS application messages) commonly select **COER** so security payloads hash to one octet string. Same *uniqueness goal* as DER; different *wire model*.

## OER mental model (X.696)

OER encodes values into **octet-aligned** fields driven by the ASN.1 type and constraints:

### Fixed-length encodings

When the abstract type has a **known size** from constraints (e.g. `INTEGER (0..255)`, fixed-size `OCTET STRING (SIZE(4))`):

- Emit that many octets **directly**.
- No length prefix.
- INTEGER range determines width (1, 2, 4, … octets) per OER rules.

Teaching sketch: constrained unsigned `0..255` → one octet; `0..65535` → two octets big-endian.

### Variable-length encodings

When size is not fixed (unconstrained INTEGER, open-ended OCTET STRING, etc.):

- Emit a **length determinant** (OER length encoding — short or multi-octet form per X.696),
- Then the contents octets.

This is closer to “length + value” than to full BER TLV: **tags are usually absent** when the schema already knows the field type/order (SEQUENCE fields are positional).

### SEQUENCE and OPTIONAL

For a SEQUENCE with OPTIONAL / DEFAULT components, OER typically prefixes a **presence bitmap** (bit string, octet-aligned) indicating which optional fields are present, then encodes present fields in schema order. No per-field context tags required for the common case (unlike BER `[0] IMPLICIT` style).

## COER = canonical OER (deterministic)

**COER** restricts OER so that encodings are unique for hashing and comparison — analogous to how **DER** restricts **BER**.

Examples of the *kind* of constraints (see X.696 COER clauses for normative detail):

- Prefer a single length-determinant form (no alternate paddings).
- INTEGER: minimal / constrained width rules without redundant octets.
- Presence bitmap and field order fixed by the schema.
- Open types / extension markers handled under canonical options.

| | DER (X.690) | COER (X.696) |
|--|-------------|--------------|
| Parent flexible rule | BER | OER |
| Tagging model | TLV identifiers | Schema-driven; presence bits |
| PKI / X.509 | Yes (RFC 5280) | No (different ecosystem) |
| ITS / V2X | Rare | Common |
| Uniqueness goal | Yes | Yes |

Never verify an IEEE 1609-style COER payload with a DER library, or vice versa.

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

- `lab_19_01_oer_fixed_var` — Fixed-width vs length-prefixed variable OER sketch
- `lab_19_02_coer_canonical` — Canonical constraints vs non-canonical OER choices
- `lab_19_03_presence_bitmap` — OPTIONAL presence bitmap for SEQUENCE fields

## Do This

1. Read this lesson; contrast TLV vs positional OER on paper.
2. Run green: `cargo test -p m19_asn1_oer_coer` or `make lab 19`
3. Study fixed/var, COER checks, bitmap packing.
4. Wipe; rebuild blind; teach “COER ≠ DER.”
5. 48h HARD MODE.

## Common Mistakes

- Parsing OER with a BER TLV parser.
- Assuming uniqueness without COER (plain OER can have alternatives).
- Ignoring presence bitmap length / padding to full octets.
- Confusing PER packed bits (X.691) with OER octet alignment (X.696).

## Extra Credit / Hard Mode

Encode a tiny SEQUENCE `{ a INTEGER(0..255), b OCTET STRING OPTIONAL }` under the teaching COER sketch; flip the optional bit and show length change.

## Standards

- **PRIMARY:** [ITU-T X.696](https://www.itu.int/rec/T-REC-X.696) (OER / COER)
- **Industry context:** IEEE 1609 / ISO ITS message sets (COER usage in deployed stacks)
- **Related:** [ASN1_ENCODING.md](../ASN1_ENCODING.md); module 07 (DER uniqueness parallel); module 20 (PER contrast)
- See also track [REFERENCES.md](../REFERENCES.md)
