# Hardcore programmer alignment — Data Formats

Not “call serde and move on.” **Own the wire** — incremental parse, framing,
token vs DOM, protobuf/ASN.1 mental models, schema evolution, zero-copy,
backpressure, and defensive limits.

| Hardcore trait | How this track trains it |
|----------------|--------------------------|
| Mental models | NeedMore vs Error; TLV; wire types |
| Failure-first | Truncation, indefinite BER, oversize |
| Ownership | Zero-copy views; sticky buffers |
| Testability | Golden vectors; fuzz-reject suites |
| Delivery | Schema registry + compat gates |
| Security | Depth/size caps — defensive only |

## Explicit non-goals

- Building exploit payloads against parsers
- Production crypto or full protobuf codegen replacements
