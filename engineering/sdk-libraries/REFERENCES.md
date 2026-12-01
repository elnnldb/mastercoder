# SDK / Libraries — standards & industry references

Citations for library/SDK engineering: SemVer, Cargo, OpenAPI as contract, SPDX/REUSE,
Keep a Changelog, plus light Java JPMS/javadoc parallels for multi-language delivery mindset.

Primary portals: [SemVer](https://semver.org/), [Cargo Book](https://doc.rust-lang.org/cargo/),
[OpenAPI](https://spec.openapis.org/oas/latest.html), [SPDX](https://spdx.dev/),
[REUSE](https://reuse.software/), [Keep a Changelog](https://keepachangelog.com/).

## Module map

| Module | Standard | Notes |
|--------|----------|-------|
| 00-library-mindset | SemVer 2.0.0; Cargo Book (package layout) | Library vs app; stable surface inventory |
| 01-api-surface-design | Rust Reference (visibility); API evolution practice | Public API map; sealed modules for evolvable traits |
| 02-semver-compat | SemVer 2.0.0; Cargo SemVer compatibility reference | API snapshots; breaking-change detector |
| 03-error-model | Rust std::error::Error; library error design practice | Typed errors; context chains without heavy deps |
| 04-config-builder | Gang of Four Builder (industry); fail-fast construction | Builder + defaults; validate on build |
| 05-sync-async-surface | Rust async book; dual API design practice | Blocking client + async façade sketch |
| 06-http-sdk-client | RFC 9110; RFC 7231 idempotent methods (via 9110) | Request pipeline; retry / idempotency hooks |
| 07-auth-hooks | RFC 6750 Bearer; OAuth 2.0 (RFC 6749) light | Token provider trait; auth middleware hook |
| 08-pagination-streaming | RFC 8288 Web Linking (cursor/next); async Stream practice | Page iterator; Stream sketch |
| 09-codegen-client-from-openapi-sketch | OpenAPI Specification 3.x | Minimal OpenAPI IR parse + client emit — link schema-codegen |
| 10-ffi-c-abi-sketch | System V ABI; Rustonomicon FFI; cbindgen (industry) | repr(C) layout; cbindgen mental model |
| 11-multi-lang-wrappers | JNI Spec (Oracle); PEP 489 (Python multi-phase init) light | JNI / Python extension *shape* as data — not full JNI |
| 12-docs-examples-doctests | rustdoc book; Cargo example targets | Snippet runner; example contract tests |
| 13-feature-flags-cargo | Cargo Book — Features | Optional features matrix; optional dep gate |
| 14-testing-contract | Consumer-driven contracts (Pact, industry); OpenAPI as oracle | Consumer-driven contract sketch; provider verify |
| 15-security-supply-chain | NTIA SBOM / SPDX; Cargo yanked crates practice | SBOM fields; deny yanked crates |
| 16-delivery-publish | Keep a Changelog; Cargo publish; SPDX / REUSE light | Version bump + Keep a Changelog; artifact layout |

## Cross-cutting

| Topic | Standard | Notes |
|-------|----------|-------|
| Versioning | [SemVer 2.0.0](https://semver.org/) | Compatibility promises for published APIs |
| Packaging (Rust) | [The Cargo Book](https://doc.rust-lang.org/cargo/) | Features, publish, manifest, workspaces |
| API contract | [OpenAPI Specification](https://spec.openapis.org/oas/latest.html) | HTTP API description → client IR |
| HTTP semantics | [RFC 9110](https://www.rfc-editor.org/rfc/rfc9110) | Methods, safety, idempotency |
| Bearer auth | [RFC 6750](https://www.rfc-editor.org/rfc/rfc6750) | Authorization header patterns |
| License identity | [SPDX License List](https://spdx.org/licenses/) / [REUSE](https://reuse.software/) | Machine-readable licensing |
| Changelog | [Keep a Changelog](https://keepachangelog.com/) | Human release notes discipline |
| SBOM | [NTIA SBOM](https://www.ntia.gov/page/software-bill-materials) / SPDX / CycloneDX | Component identity fields |
| Java modules / docs (light) | [JPMS](https://openjdk.org/projects/jigsaw/spec/) / [Javadoc](https://docs.oracle.com/en/java/javase/21/docs/specs/javadoc/doc-comment-spec.html) | Parallel packaging & doc mindset for wrappers |
| Consumer contracts | Pact / CDC (industry) | Consumer-driven verification |

## Related tracks

- [`../../data/schema-codegen/`](../../data/schema-codegen/) — schema & codegen craft
- [`../se-arch/`](../se-arch/) — API versioning & architecture decisions
- [`../../languages/rust/`](../../languages/rust/) — language delivery (`18-crate-delivery`, features, FFI)
- [`../../languages/java/`](../../languages/java/), [`../../languages/python/`](../../languages/python/) — language packaging parallels
