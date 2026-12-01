# Rust — Standards & References

| Module | Spec / Standard | Notes |
|--------|-----------------|-------|
| 00–06 Ownership → errors | [The Rust Reference](https://doc.rust-lang.org/reference/); [The Rust Book](https://doc.rust-lang.org/book/) | Normative language rules vs tutorial |
| 01 Lifetimes | Rust Reference — Type system / borrowing | Lifetime elision rules are normative in the Reference |
| 07 Macros | [Macros chapter (Reference)](https://doc.rust-lang.org/reference/macros.html); [Macro By Example](https://doc.rust-lang.org/reference/macros-by-example.html) | `macro_rules!` vs proc macros |
| 08–09 Concurrency / async | [Rust Reference](https://doc.rust-lang.org/reference/); [async book](https://rust-lang.github.io/async-book/); [RFC 2394 async/await](https://rust-lang.github.io/rfcs/2394-async_await.html) | std threads + Future model |
| 10 Unsafe / FFI | [The Rustonomicon](https://doc.rust-lang.org/nomicon/); [Unsafe Code Guidelines](https://rust-lang.github.io/unsafe-code-guidelines/) | Stacked Borrows / aliasing models evolve — check current UCG |
| 16 Cargo | [Cargo Book](https://doc.rust-lang.org/cargo/); [crates.io policies](https://crates.io/policies) | Manifest, features, publishing |
| 17 Security | [RustSec Advisory Database](https://rustsec.org/); CERT-style secure coding via ownership | Prefer audited crates for crypto |
| 18 Crate delivery | [Semantic Versioning](https://semver.org/); Cargo Book — Publishing | API stability conventions |
| 19 OTel | [OpenTelemetry Spec](https://opentelemetry.io/docs/specs/) | Observability wire/semantic conventions |
| Track-wide | [rust-lang/rfcs](https://github.com/rust-lang/rfcs); [Unicode Standard](https://www.unicode.org/standard/standard.html) | Language evolution; `char` is Unicode scalar value |
| Numeric | [IEEE 754](https://standards.ieee.org/ieee/754/6210/) | `f32`/`f64` floating point |

**PRIMARY:** [The Rust Reference](https://doc.rust-lang.org/reference/).
