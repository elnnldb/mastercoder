# 13 — Functional Deep

Rust is multi-paradigm. Expert FP here means **pure cores, combinators, and iterator pipelines** — not category-theory cosplay.

## Mental model

```
pure domain  →  Result/Option combinators  →  impure edges (IO, time, RNG)
```

## Tools

- `compose` / `pipe` for readable transformations  
- `and_then`, `map`, `map_err`, `transpose`, `ok_or`  
- Immutable updates via ownership (`add_item(cart) -> Cart`)


## Diagram

```text
value ──▶ map ──▶ filter ──▶ fold → result
  pure f(x) · compose g∘f · immutable data
  effects at the edges, not in the core
```

## Labs

- `13-01` — compose / pipe
- `13-02` — Result combinators
- `13-03` — pure cart domain

## Checkpoint

1. Where does impurity belong in a CLI that calls an HTTP API?
2. When is `unwrap` OK inside a pure test helper vs production?

## Standards

**PRIMARY:** [The Rust Reference](https://doc.rust-lang.org/reference/).
Track catalog: [REFERENCES.md](../REFERENCES.md).
