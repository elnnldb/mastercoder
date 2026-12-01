# Standards & RFC references

Cite primary standards so parsers, framing, and interoperability claims can be checked against **authoritative** text—not blog folklore. Labs are educational sketches; when behavior must match the real world, the RFC/ISO/OASIS/IEEE document wins.

Links prefer public landing pages ([IETF Datatracker](https://datatracker.ietf.org/), OASIS, ISO catalog, Bluetooth SIG, IEEE) where available. Paywalled ISO/IEEE docs are still cited by number.


## Data formats

| Module | Standard / RFC | Notes |
|--------|----------------|-------|
| `00-streaming-mindset` | Industry practice (streaming parsers) | Don't require full buffers |
| `01-framing-length-prefix` | Industry practice; length fields in many RFCs (e.g. [RFC 8446](https://datatracker.ietf.org/doc/html/rfc8446)) | Length-prefix framing |
| `02-json-tokenizer` | [RFC 8259](https://datatracker.ietf.org/doc/html/rfc8259) (JSON) | Lexical structure |
| `03-json-dom-vs-sax` | RFC 8259; industry SAX/DOM parser designs | Event vs tree APIs |
| `04-protobuf-wire-types` | [Protocol Buffers Encoding](https://protobuf.dev/programming-guides/encoding/) (Google; not RFC) | Wire types |
| `05-protobuf-decode-sketch` | Protocol Buffers Encoding (Google) | Decode sketches |
| `06-asn1-ber-tlv` | [ITU-T X.680](https://www.itu.int/rec/T-REC-X.680) (ASN.1); [X.690](https://www.itu.int/rec/T-REC-X.690) (BER) | BER TLV / classes / indefinite |
| `07-asn1-der-strict` | [ITU-T X.690](https://www.itu.int/rec/T-REC-X.690) DER; [RFC 5280](https://datatracker.ietf.org/doc/html/rfc5280) (X.509 usage) | Unique encoding |
| `08-csv-edge-cases` | [RFC 4180](https://datatracker.ietf.org/doc/html/rfc4180) (CSV) | Quotes / newlines |
| `09-schema-evolution` | Protobuf/JSON Schema evolution guides (industry); optional [OpenAPI](https://spec.openapis.org/) | Compat rules |
| `10-zero-copy-views` | Industry practice (slices / shared buffers) | Views without copy |
| `11-backpressure-parsers` | Industry practice (bounded parsers under load) | Bound memory |
| `12-fuzz-reject-garbage` | Industry practice (reject-first parsers / fuzzing) | Hostile inputs |
| `13-xp-golden-vectors` | Industry practice (canonical test vectors) | Bit-exact fixtures |
| `14-production-partial-messages` | Industry practice (incremental framing) | Partial messages |
| `15-security-parser-dos` | Industry practice (parser DoS mitigations) | Amplification / recursion limits |
| `16-delivery-schema-registry-sketch` | Industry practice (schema registry patterns — not a single RFC) | Schema registries |
| `17-asn1-encoding-rules-map` | [X.690](https://www.itu.int/rec/T-REC-X.690), [X.691](https://www.itu.int/rec/T-REC-X.691), [X.693](https://www.itu.int/rec/T-REC-X.693), [X.696](https://www.itu.int/rec/T-REC-X.696), [X.697](https://www.itu.int/rec/T-REC-X.697) | Encoding-rules family map |
| `18-asn1-cer-canonical` | [ITU-T X.690](https://www.itu.int/rec/T-REC-X.690) CER | CER vs DER |
| `19-asn1-oer-coer` | [ITU-T X.696](https://www.itu.int/rec/T-REC-X.696); IEEE 1609 / ISO ITS (industry COER use) | OER / COER |
| `20-asn1-per-aligned` | [ITU-T X.691](https://www.itu.int/rec/T-REC-X.691); 3GPP ASN.1 codecs (industry) | PER / UPER |

Comparison table: [ASN1_ENCODING.md](./ASN1_ENCODING.md).

When a row says **industry practice**, there is no single IETF/ISO document that fully specifies the lab—use the closest normative source and document assumptions.
