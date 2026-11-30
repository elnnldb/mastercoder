# MasterCoder

Multi-language **hardcore programmer** tracks — language mastery, algorithms, production patterns, security, and delivery.

| Track | Path | Focus |
|-------|------|--------|
| JavaScript / TypeScript / React | [`js/`](./js/) | Language + React + production |
| Rust | [`rust/`](./rust/) | Ownership → async → crates |
| Data structures & algorithms | [`ds/`](./ds/) | Complexity → graphs → DP |
| Dart | [`dart/`](./dart/) | Null safety → isolates → packages |
| Flutter | [`flutter/`](./flutter/) | Widgets → architecture → plugins |

## Quick start

```bash
# JS / TS / React
cd js && npm install && npm test

# Rust
cd rust && cargo test --workspace

# DSA (Rust-based)
cd ds && cargo test --workspace

# Dart
cd dart && dart test   # or per-module pub get / test

# Flutter
cd flutter && flutter test   # or per-module
```

Each language folder is self-contained (own tooling, lessons, labs, projects).

## Layout

```
mastercoder/
  README.md
  js/
  rust/
  ds/
  dart/
  flutter/
```
