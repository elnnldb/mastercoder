# 12 — Design Patterns (idiomatic Rust)

Gang-of-Four patterns map differently when you have ownership, traits, and typestate.

## Patterns that earn their keep

| Pattern | Rust shape |
|---------|------------|
| Newtype | `struct UserId(u64)` — units & invariants |
| Builder | Owned setters → `build() -> Result` |
| Typestate | `Post<Draft>` / `Post<Published>` — illegal states unrepresentable |
| Middleware | Nested `Fn(Req, Next) -> Res` (Tower-style) |
| Visitor | Prefer `enum` + match unless open set of ops |

## Expert bar

Name the smell → pick the lightest pattern → stop. Typestate > runtime boolean flags when transitions matter.


## Diagram

```text
Intent → choose pattern → structure → tradeoffs
  Creational: Factory / Builder / Singleton*
  Structural: Adapter / Decorator / Facade
  Behavioral: Strategy / Observer / Command
  (*prefer DI over global singleton)
```

## Labs

- `12-01` — Newtype + builder
- `12-02` — Typestate post
- `12-03` — Middleware chain

## Checkpoint

1. When is typestate overkill?
2. How does middleware composition order interact with “outermost wrap”?

## Standards

**PRIMARY:** [The Rust Reference](https://doc.rust-lang.org/reference/).
Track catalog: [REFERENCES.md](../REFERENCES.md).
