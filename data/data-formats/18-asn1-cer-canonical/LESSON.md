# 18 — ASN.1 CER canonical

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## CER vs DER (both “canonical,” different choices)

**Canonical Encoding Rules (CER)** and **Distinguished Encoding Rules (DER)** are both defined in **ITU-T X.690** as ways to get a unique encoding. They start from BER TLV but apply **different** restrictions.

| Topic | DER | CER |
|-------|-----|-----|
| Constructed length | **Definite**, shortest | Prefer **indefinite** (`0x80` + EOC) for constructed |
| Primitive length | Definite shortest | Definite shortest |
| BIT STRING / OCTET STRING | Always **primitive** | May be **constructed** and **fragmented** into bounded chunks (CER fragment size rules) |
| BOOLEAN / INTEGER minimal rules | Strict | Strict (canonical content rules) |
| Typical ecosystem | X.509, CMS, OpenSSL | Rare in PKI; useful when streaming large values |

**Remember:** “canonical” ≠ “the PKI one.” PKI standardized on **DER**. CER exists so large constructed values can be emitted without knowing total length up front (indefinite) while still aiming at a single preferred encoding.

## Fragmented strings (sketch)

CER allows constructed BIT STRING / OCTET STRING as a sequence of primitive fragments ending with EOC when indefinite. Fragment size is constrained by the CER clause in X.690 (teaching labs use a simplified max fragment length). DER forbids this path entirely — one primitive TLV only.

## When CER is used

- Specs that explicitly say CER (uncommon compared to DER).  
- Teaching / tooling that wants canonical BER *with* indefinite constructed forms.  
- Not the default assumption for certificate bytes on disk.

If a library says “canonical ASN.1” without CER vs DER, ask which X.690 profile.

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

- `lab_18_01_cer_vs_der` — Classify length/form choices as CER-preferred vs DER-required
- `lab_18_02_cer_string_fragments` — Sketch CER chunking of OCTET STRING vs DER primitive

## Do This

1. Read this lesson; write a one-sentence “CER ≠ DER” explanation.
2. Run green: `cargo test -p m18_asn1_cer_canonical` or `make lab 18`
3. Study classifiers; connect to X.690 CER clause.
4. Wipe; rebuild blind.
5. 48h HARD MODE.

## Common Mistakes

- Using indefinite length in a DER validator because “CER does it.”
- Assuming OpenSSL encodes certs with CER.
- Forgetting EOC still applies to CER indefinite constructed.

## Extra Credit / Hard Mode

Implement a tiny CER encoder for SEQUENCE that always emits indefinite length and EOC; show DER reject of the same bytes.

## Standards

- **PRIMARY:** [ITU-T X.690](https://www.itu.int/rec/T-REC-X.690) CER clauses
- **Related:** modules 06–07; [ASN1_ENCODING.md](../ASN1_ENCODING.md)
- See also track [REFERENCES.md](../REFERENCES.md)
