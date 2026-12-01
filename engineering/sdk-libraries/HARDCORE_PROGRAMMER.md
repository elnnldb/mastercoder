# Hardcore programmer alignment — SDK / Libraries

Not “wrap an HTTP client and ship.” **Design surfaces others can depend on for years** —
stable APIs, typed errors, SemVer honesty, docs that run, and delivery that audits.

| Hardcore trait | How this track trains it |
|----------------|--------------------------|
| Mental models | Library vs app; sealed traits; API snapshots |
| Failure-first | Typed errors; validate-on-build; fail-closed yank audit |
| Ownership | Public surface inventory; feature matrix conflicts |
| Testability | Snippet runner; consumer-driven contracts |
| Delivery | Changelog + artifact layout; SBOM fields |
| Security | Token provider hooks; supply-chain deny yanked |

## Explicit non-goals

- Framework tourism without a versioning story
- Publishing crates with unbounded `pub use`
- Full JNI / PyO3 implementations (shapes only — see modules 10–11)
- Ignoring OpenAPI / schema-codegen when the API is the product
