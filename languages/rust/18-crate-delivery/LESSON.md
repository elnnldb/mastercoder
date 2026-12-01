# 18 — Crate Delivery

Shipping a library is part of the product: **semver, `pub` surface, docs, manifest.**

## Semver (Rust-specific)

- Removing/`pub` narrowing → **major**  
- Adding compatible API → **minor**  
- Bugfix / docs → **patch**  
- Trailing commas / hidden type changes can still break — know [API evolution](https://rust-lang.github.io/api-guidelines/).

## Checklist

- Minimal `pub use` — no `_internals`  
- `license`, `readme`, `repository`, `exclude`  
- `cargo publish --dry-run`  
- docs.rs builds with default features  


## Diagram

```text
src ──▶ cargo package ──▶ crates.io
                 │              │
              version         features
              semver          (default / optional)
```

## Labs

- `18-01` semver classify + bump  
- `18-02` public API lock  
- `18-03` manifest hygiene answers  

## Checkpoint

1. Is adding a public enum variant a breaking change?
2. What belongs in `exclude` before publish?

## Standards

**PRIMARY:** [The Rust Reference](https://doc.rust-lang.org/reference/).
Track catalog: [REFERENCES.md](../REFERENCES.md).
