# 20 — ASN.1 PER / UPER (aligned)

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Packed Encoding Rules

**PER** (**ITU-T X.691**) packs fields into a bit-oriented stream using the ASN.1 schema constraints. Tags are normally **not** on the wire; field identity comes from position and presence bits.

| Variant | Alignment | Typical note |
|---------|-----------|--------------|
| **PER ALIGNED** | Pad to octet boundaries at defined points | Slightly larger; easier some implementations |
| **UPER** (UNALIGNED) | No padding between fields | Densest; common in 3GPP |

**3GPP** cellular specs historically lean on PER/UPER codecs for RRC and related ASN.1 — bandwidth dominates over human readability.

## OPTIONAL bitmap + constrained INTEGER

Teaching core (simplified):

1. For SEQUENCE with `n` OPTIONAL fields, emit an `n`-bit **preamble** (presence map).  
2. Encode present fields in declaration order.  
3. Constrained `INTEGER (lb..ub)` encodes as a bit-field of width `ceil(log2(ub-lb+1))` (range encoding) — not a full BER INTEGER TLV.

ALIGNED PER may insert pad bits to reach octet boundaries between certain fields; UPER does not. Labs sketch the bit packing; they are not a full X.691 encoder.

## Contrast

| | PER/UPER | OER/COER | BER/DER |
|--|----------|----------|---------|
| Density | Highest | Medium | Lowest (TLV tax) |
| Alignment | Bit / optional pad | Octet | Octet TLV |
| ITU | X.691 | X.696 | X.690 |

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

- `lab_20_01_optional_bitmap` — Pack OPTIONAL presence bits (PER preamble sketch)
- `lab_20_02_constrained_int_bits` — Bit-pack constrained INTEGER; note aligned vs unaligned

## Do This

1. Read this lesson; compute bits needed for `INTEGER (0..7)`.
2. Run green: `cargo test -p m20_asn1_per_aligned` or `make lab 20`
3. Study bit packing; say aloud where ALIGNED would pad.
4. Wipe; rebuild blind.
5. 48h HARD MODE.

## Common Mistakes

- Emitting BER tags inside a PER codec.
- Using byte-oriented OER length rules for PER range fields.
- Forgetting preamble bits when OPTIONALs exist.
- Confusing ALIGNED padding with COER octet alignment (different standards).

## Extra Credit / Hard Mode

Extend the constrained INTEGER lab to `lb != 0` (offset by lower bound before packing).

## Standards

- **PRIMARY:** [ITU-T X.691](https://www.itu.int/rec/T-REC-X.691) (PER ALIGNED / UNALIGNED)
- **Industry:** 3GPP ASN.1 codecs (PER/UPER)
- **Related:** [ASN1_ENCODING.md](../ASN1_ENCODING.md); module 19 (OER contrast)
- See also track [REFERENCES.md](../REFERENCES.md)
