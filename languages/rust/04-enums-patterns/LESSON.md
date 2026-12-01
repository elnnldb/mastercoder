# 04 — Enums & Pattern Matching

Enums + exhaustive `match` are how Rust encodes **closed** state spaces.

## Mental model

```
enum → tagged union
match → must cover all variants (or .. / _)
guards / @ bindings → refine without losing values
! / empty enum → uninhabited; proves unreachable branches
```

## Expert habits

- Prefer named variants over `bool` pairs (`(started, finished)`).
- Avoid `_` when adding a variant should break the build.
- `if let` / `let … else` for one-variant focus; `match` when multi-way.


## Diagram

```text
enum E { A(T), B { x: U }, C }
match e { A(v) => ..., _ => ... }  // exhaustive
  if let · while let · matches!
```

## Labs

- `04-01` — Exhaustive traffic light
- `04-02` — Guards & bindings
- `04-03` — `Void` / absurd / infallible unwrap

## Checkpoint

1. When is `_ =>` a footgun?
2. What does an empty enum buy you in APIs?

## Standards

**PRIMARY:** [The Rust Reference](https://doc.rust-lang.org/reference/).
Track catalog: [REFERENCES.md](../REFERENCES.md).
