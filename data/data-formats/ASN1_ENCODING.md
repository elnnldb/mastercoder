# ASN.1 encoding rules — comparison

ASN.1 **types** live in **ITU-T X.680**. **Encoding rules** map values to octets. Pick the rule set explicitly; “ASN.1 bytes” is underspecified.

| Rule | ITU-T | Uniqueness | Wire model (one line) | Typical domains |
|------|-------|------------|----------------------|-----------------|
| **BER** | [X.690](https://www.itu.int/rec/T-REC-X.690) | Non-unique | TLV; flexible length / fragmentation | Legacy, flexible encoders |
| **CER** | [X.690](https://www.itu.int/rec/T-REC-X.690) | Canonical | BER-shaped; indefinite constructed preferred; chunked strings | Rare; streaming-friendly canonical BER |
| **DER** | [X.690](https://www.itu.int/rec/T-REC-X.690) | Distinguished / unique | Restricted BER-TLV (definite, shortest, minimal INTEGER, …) | X.509, CMS, signatures ([RFC 5280](https://datatracker.ietf.org/doc/html/rfc5280)) |
| **PER** (ALIGNED) | [X.691](https://www.itu.int/rec/T-REC-X.691) | Not a uniqueness profile* | Packed bits; pad to octets at defined points | Telecom / 3GPP-style codecs |
| **UPER** | [X.691](https://www.itu.int/rec/T-REC-X.691) | Not a uniqueness profile* | Packed bits; no inter-field padding | 3GPP / bandwidth-tight radio |
| **OER** | [X.696](https://www.itu.int/rec/T-REC-X.696) | Non-unique | Octet-aligned; fixed or length-prefixed; presence bitmap | Compact schema-driven codecs |
| **COER** | [X.696](https://www.itu.int/rec/T-REC-X.696) | Canonical / unique | Restricted OER | ITS / V2X (e.g. IEEE 1609 / ISO ITS stacks) |
| **XER** | [X.693](https://www.itu.int/rec/T-REC-X.693) | Non-unique | XML text | Debug, document exchange |
| **JER** | [X.697](https://www.itu.int/rec/T-REC-X.697) | Non-unique | JSON text | Debug, web-facing ASN.1 |

\*PER/UPER encodings are determined by the schema + ALIGNED/UNALIGNED choice, but they are not the X.690 “canonical subset of BER” mechanism. Do not treat them as drop-in replacements for DER/COER signature hashing without a profile that guarantees the octets you hash.

## Family tree

```
X.680 types
 ├── X.690  BER → CER / DER
 ├── X.691  PER ALIGNED / UPER
 ├── X.696  OER → COER
 ├── X.693  XER
 └── X.697  JER
```

## Track modules

| Module | Focus |
|--------|--------|
| [06-asn1-ber-tlv](./06-asn1-ber-tlv/) | BER TLV, classes, indefinite |
| [07-asn1-der-strict](./07-asn1-der-strict/) | DER uniqueness gates |
| [17-asn1-encoding-rules-map](./17-asn1-encoding-rules-map/) | Catalog + use-case picker |
| [18-asn1-cer-canonical](./18-asn1-cer-canonical/) | CER vs DER |
| [19-asn1-oer-coer](./19-asn1-oer-coer/) | OER / COER (+ presence bitmap) |
| [20-asn1-per-aligned](./20-asn1-per-aligned/) | PER/UPER packed sketch |

## Quick picker

| Need | Prefer |
|------|--------|
| Sign / hash certificates | **DER** |
| Sign / hash ITS security payloads | **COER** |
| Air-interface / 3GPP ASN.1 | **PER / UPER** |
| Human-readable dump | **XER** or **JER** |
| Maximum encoder freedom | **BER** |

Labs are teaching sketches — production systems use vetted ASN.1 toolchains. Normative behavior always loses to the ITU-T recommendation text.
