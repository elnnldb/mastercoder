# Schema Codegen Master — ASN.1 / schemas → multi-target emit

Hardcore track for the **compiler pipeline** from data-format schemas (ASN.1 teaching
subset and related ideas) to **code generation** for Rust, Java, and pluggable targets:
IR mindset, AST, type mapping, encoding-aware IR, emit backends, name hygiene,
OPTIONAL/presence, constraints, goldens, versioning, CLI, oracles, defensive limits,
and SDK packaging sketches.

Language: **Rust** (cargo workspace). Domain policy: Rust/C/C++ for domain tracks.

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)
- Sibling encodings: [`../data-formats/ASN1_ENCODING.md`](../data-formats/ASN1_ENCODING.md),
  [`../data-formats/REFERENCES.md`](../data-formats/REFERENCES.md)

```bash
cd mastercoder/data/schema-codegen
cargo test --workspace --lib
make test
make lab 00
./scripts/run-lab.sh 00-01
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Codegen mindset](./00-codegen-mindset/) | Pipeline stages + IR nodes |
| 01 | [Schema AST](./01-schema-ast/) | Tokenize + parse SEQUENCE (teaching subset) |
| 02 | [Type mapping](./02-type-mapping/) | ASN.1 → Rust/Java tables |
| 03 | [Encoding-aware IR](./03-encoding-aware-ir/) | Attach BER/DER/COER/PER; emit strategy |
| 04 | [Rust emit](./04-rust-emit/) | Structs + encode/decode stubs |
| 05 | [Java emit](./05-java-emit/) | Class + record stubs |
| 06 | [Multi-target backend](./06-multi-target-backend/) | Emitter trait + dispatch |
| 07 | [Name mangling](./07-name-mangling-packages/) | Keywords + module → package/crate |
| 08 | [Optional / presence](./08-optional-presence/) | Option/Optional + OER/PER bitmap notes |
| 09 | [Constraint codegen](./09-constraint-codegen/) | SIZE/RANGE validation helpers |
| 10 | [Golden roundtrip](./10-golden-roundtrip/) | Fixture bytes vs golden |
| 11 | [Versioning compat](./11-versioning-compat/) | Additive OPTIONAL + reserved tags |
| 12 | [Tooling CLI](./12-tooling-cli/) | clap-less argv → out dir plan |
| 13 | [Testing oracle](./13-testing-oracle/) | Compare emitter field sets |
| 14 | [Security codegen](./14-security-codegen/) | Reject huge SIZE + deep nesting |
| 15 | [Delivery packaging](./15-delivery-sdk-packaging/) | Crate + Maven/JAR layout sketches |

## Capstones

See [`projects/`](./projects/).

## Rules

- Schema → AST → IR → Emit. Never emit host syntax straight from raw text.
- Encoding rule is part of the IR contract — “ASN.1 bytes” is underspecified.
- Teaching emitters are sketches — production uses asn1c / commercial compilers / protoc / OpenAPI Generator.
