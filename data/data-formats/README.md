# Data Formats Master — streams, parsing, ASN.1 / JSON / protobuf

Hardcore track for **incremental parsers**, framing, JSON tokenize/DOM/SAX,
protobuf wire types, ASN.1 BER/DER/CER/OER/COER/PER, CSV edges, schema evolution,
zero-copy, backpressure, fuzz-reject, golden vectors, partial messages, parser
DoS limits, and a schema-registry sketch.

Language: **Rust** (cargo workspace).

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)
- ASN.1 encoding rules: [ASN1_ENCODING.md](./ASN1_ENCODING.md)
- Schema → codegen companion: [`../schema-codegen/`](../schema-codegen/)

```bash
cd mastercoder/data/data-formats
cargo test --workspace
make test
make lab 00
./scripts/run-lab.sh 00-01
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Streaming mindset](./00-streaming-mindset/) | Incremental consume + NeedMore |
| 01 | [Framing](./01-framing-length-prefix/) | u32 BE frames + split stream |
| 02 | [JSON tokenizer](./02-json-tokenizer/) | Tokens + escapes |
| 03 | [DOM vs SAX](./03-json-dom-vs-sax/) | Events + DOM build |
| 04 | [Protobuf wire types](./04-protobuf-wire-types/) | Keys + skip unknown |
| 05 | [Protobuf decode](./05-protobuf-decode-sketch/) | Varint + length-delimited |
| 06 | [ASN.1 BER TLV](./06-asn1-ber-tlv/) | TLV, tag class, indefinite walk |
| 07 | [ASN.1 DER strict](./07-asn1-der-strict/) | Indefinite reject, shortest length, INTEGER/SET OF |
| 08 | [CSV edge cases](./08-csv-edge-cases/) | Quotes + embedded newlines |
| 09 | [Schema evolution](./09-schema-evolution/) | Skip unknown + defaults |
| 10 | [Zero-copy views](./10-zero-copy-views/) | Slice views + split borrow |
| 11 | [Backpressure](./11-backpressure-parsers/) | Cap + pause/resume |
| 12 | [Fuzz reject](./12-fuzz-reject-garbage/) | Fail closed + no panic |
| 13 | [Golden vectors](./13-xp-golden-vectors/) | Varint + TLV goldens |
| 14 | [Partial messages](./14-production-partial-messages/) | Assembler + sticky buffer |
| 15 | [Parser DoS defense](./15-security-parser-dos/) | Depth + size limits |
| 16 | [Schema registry](./16-delivery-schema-registry-sketch/) | Id lookup + compat |
| 17 | [Encoding rules map](./17-asn1-encoding-rules-map/) | BER…JER catalog + picker |
| 18 | [ASN.1 CER](./18-asn1-cer-canonical/) | CER vs DER + fragments |
| 19 | [ASN.1 OER/COER](./19-asn1-oer-coer/) | Fixed/var, COER, presence bitmap |
| 20 | [ASN.1 PER](./20-asn1-per-aligned/) | OPTIONAL bits + constrained INT |

## Capstones

See [`projects/`](./projects/).

## Rules

- Prefer incremental, bounded parsers — never unbounded alloc on attacker length.
- NeedMore ≠ Error. Fail closed on garbage.
- Teaching decoders are sketches — production uses vetted libraries.
