# SDK / Libraries Master — building libraries others consume (Rust)

Library mindset → API surface → SemVer compat → errors → builders → sync/async →
HTTP client SDK → auth hooks → pagination → OpenAPI client IR → FFI → multi-lang
wrapper shapes → docs/examples → Cargo features → contracts → supply chain → publish.

Language: **Rust** (Cargo workspace). Labs are complete worked examples with
`#[cfg(test)]` contracts — no empty TODOs.

Cross-links: [`../../data/schema-codegen/`](../../data/schema-codegen/), [`../se-arch/`](../se-arch/),
language delivery modules (`../../languages/rust/18-crate-delivery/`, `../../languages/java/`, `../../languages/python/`).

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

```bash
cd mastercoder/engineering/sdk-libraries
cargo test --workspace --lib   # or: make test
make lab 00-01                 # one lab
./scripts/run-lab.sh 00-01
make lab 00                    # whole module
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Library mindset](./00-library-mindset/) | Library vs app; stable surface |
| 01 | [API surface design](./01-api-surface-design/) | Public map; sealed modules |
| 02 | [SemVer compat](./02-semver-compat/) | Snapshot + breaking detector |
| 03 | [Error model](./03-error-model/) | Typed errors + context chain |
| 04 | [Config builder](./04-config-builder/) | Builder defaults + validate |
| 05 | [Sync/async surface](./05-sync-async-surface/) | Blocking + async façade |
| 06 | [HTTP SDK client](./06-http-sdk-client/) | Pipeline; retry/idempotency |
| 07 | [Auth hooks](./07-auth-hooks/) | Token provider trait |
| 08 | [Pagination / streaming](./08-pagination-streaming/) | Page iter + Stream sketch |
| 09 | [OpenAPI → client IR](./09-codegen-client-from-openapi-sketch/) | Minimal codegen IR |
| 10 | [FFI / C ABI](./10-ffi-c-abi-sketch/) | repr(C) + cbindgen model |
| 11 | [Multi-lang wrappers](./11-multi-lang-wrappers/) | JNI/Python shapes as data |
| 12 | [Docs / examples](./12-docs-examples-doctests/) | Snippet runner + contracts |
| 13 | [Cargo features](./13-feature-flags-cargo/) | Feature matrix + optional deps |
| 14 | [Contract testing](./14-testing-contract/) | Consumer-driven + verify |
| 15 | [Supply chain](./15-security-supply-chain/) | SBOM fields; deny yanked |
| 16 | [Delivery / publish](./16-delivery-publish/) | Changelog + artifact layout |

## Capstones

See [`projects/`](./projects/).

## Rules

- Public surface is a product — inventory it.
- SemVer honesty over "everyone will update."
- Fail at build/config time, not on first request.
- Retries respect idempotency.
- Docs and examples are tested contracts.
