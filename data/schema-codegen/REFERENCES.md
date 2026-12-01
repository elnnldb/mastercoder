# Standards & tooling references

Cite primary standards so schema and codegen claims can be checked against **authoritative**
text—not blog folklore. Labs are educational sketches of a **compiler pipeline**; production
interop uses vetted toolchains (asn1c, commercial ASN.1 compilers, protoc, OpenAPI Generator).

Links prefer public landing pages ([ITU](https://www.itu.int/), [IETF Datatracker](https://datatracker.ietf.org/),
protobuf / OpenAPI docs) where available. Paywalled ISO/ITU docs are still cited by number.

**Sibling track:** [`../data-formats/REFERENCES.md`](../data-formats/REFERENCES.md) ·
[`../data-formats/ASN1_ENCODING.md`](../data-formats/ASN1_ENCODING.md).

## Schema / ASN.1 / encodings

| Topic | Citation |
|-------|----------|
| ASN.1 types | [ITU-T X.680](https://www.itu.int/rec/T-REC-X.680) |
| BER / CER / DER | [ITU-T X.690](https://www.itu.int/rec/T-REC-X.690) |
| PER / UPER | [ITU-T X.691](https://www.itu.int/rec/T-REC-X.691) |
| OER / COER | [ITU-T X.696](https://www.itu.int/rec/T-REC-X.696) |
| XER | [ITU-T X.693](https://www.itu.int/rec/T-REC-X.693) |
| JER | [ITU-T X.697](https://www.itu.int/rec/T-REC-X.697) |

## Industry toolchains (production analogs)

| Tooling | Role |
|---------|------|
| **asn1c** (open source) / **OSS Nokalva** / other commercial ASN.1 compilers | Schema → codecs; industry ground truth for ASN.1 |
| **protoc** + plugins | Protocol Buffers schema → multi-language stubs |
| **OpenAPI Generator** | OpenAPI → client/server SDKs |
| **JSON Schema** tooling | Schema validation / codegen ecosystem |

## Module → standard map

| Module | Standard / RFC / practice | Notes |
|--------|---------------------------|-------|
| `00-codegen-mindset` | Industry practice (compiler pipelines); X.680 context | IR between schema and emit |
| `01-schema-ast` | [ITU-T X.680](https://www.itu.int/rec/T-REC-X.680) | Teaching subset lexer/parser |
| `02-type-mapping` | X.680 types; industry language mappings | Rust/Java tables |
| `03-encoding-aware-ir` | X.690 / X.691 / X.696; [ASN1_ENCODING.md](../data-formats/ASN1_ENCODING.md) | Attach rule to IR |
| `04-rust-emit` | Industry practice (codegen emitters) | Struct + codec stubs |
| `05-java-emit` | Industry practice (Java generators) | Class / record stubs |
| `06-multi-target-backend` | Industry practice (protoc plugins / OpenAPI Generator) | Emitter trait |
| `07-name-mangling-packages` | Industry practice (identifier hygiene) | Keywords + paths |
| `08-optional-presence` | X.680 OPTIONAL; X.696 / X.691 presence | Option + bitmap notes |
| `09-constraint-codegen` | X.680 constraints (SIZE / range) | Validation helpers |
| `10-golden-roundtrip` | X.690-shaped teaching TLV; golden-vector practice | Fixtures |
| `11-versioning-compat` | Industry schema evolution; protobuf reserved fields analog | Additive / reserved |
| `12-tooling-cli` | Industry practice (asn1c / protoc / openapi-generator CLIs) | Argv → out dir |
| `13-testing-oracle` | Industry practice (multi-generator oracles) | Field-set compare |
| `14-security-codegen` | Industry practice (codegen/parser DoS limits) | Defensive caps |
| `15-delivery-sdk-packaging` | Industry practice (crate / Maven packaging) | SDK layout sketches |

When a row says **industry practice**, there is no single IETF/ISO document that fully specifies the lab—use the closest normative source and document assumptions.
