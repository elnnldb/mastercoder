# Hardcore programmer alignment — Schema Codegen

Not “run openapi-generator and move on.” **Own the compiler pipeline** — schema
lex/parse, IR, type mapping, encoding-rule attachment, multi-target emit,
constraints, goldens, versioning, and defensive limits.

| Hardcore trait | How this track trains it |
|----------------|--------------------------|
| Mental models | Schema → AST → IR → Emit |
| Failure-first | Huge SIZE, deep nesting, bad argv |
| Ownership | Shared IR; pluggable Emitter backends |
| Testability | Golden TLV roundtrips; emitter oracles |
| Delivery | Generated crate / Maven layout sketches |
| Security | Caps on SIZE + recursion — defensive only |

## Explicit non-goals

- Replacing asn1c / commercial ASN.1 compilers / protoc
- Full ITU X.680 grammar or complete BER/DER/PER codecs
- Building exploit payloads against generated parsers
