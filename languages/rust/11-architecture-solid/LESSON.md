# 11 — Architecture & SOLID in Rust

Rust has no inheritance hierarchy. **Traits are ports.** Structs are adapters. Composition wins.

## Mapping SOLID

| Letter | Rust idiom |
|--------|------------|
| S | Small crates / modules with one reason to change |
| O | New `impl Trait` + registry instead of editing match soup |
| L | Trait impls honor the contract (no surprising panics) |
| I | Narrow traits (`Read`/`Write`) over god traits |
| D | Depend on `dyn Trait` / generics, not concrete IO |

## Expert bar

- Domain crate has **zero** tokio/reqwest/sqlx in core.  
- Inject stores via traits.  
- Feature-gate adapters.


## Diagram

```text
Client ──▶ Port/Interface
              │
     ┌────────┼────────┐
     ▼        ▼        ▼
  Impl A   Impl B   Mock
  (SRP: one reason to change; DIP: depend on abstractions)
```

## Labs

- `11-01` SRP + DIP archive service  
- `11-02` OCP strategy registry  
- `11-03` ISP segregation  

## Checkpoint

1. Where does your “god module” live today?
2. What trait would unlock testing without a database?

## Standards

**PRIMARY:** [The Rust Reference](https://doc.rust-lang.org/reference/).
Track catalog: [REFERENCES.md](../REFERENCES.md).
