# 02 — Types, Generics & Traits

Generics monomorphize. Trait objects erase. Associated types name output relationships. GATs unlock lending patterns.

## Mental model

```
impl Trait  → static dispatch (monomorphized)
dyn Trait   → fat pointer (data + vtable)
associated type → one Output per impl (not a generic param on the trait method)
GAT         → type Item<'a> that borrows from self
```

## Rules that matter

1. Prefer `impl Trait` in arguments for simple cases; `dyn Trait` when you need heterogeneous collections or smaller binaries.
2. Associated types beat extra type parameters when there is **one** natural choice per impl (`Iterator::Item`).
3. Orphan rules: you can impl your trait for foreign types, or foreign traits for your types — not foreign-for-foreign.
4. GATs: use when an associated type must capture a borrow of `self` (lending iterator).


## Diagram

```text
struct/enum + impl Trait for T
  generics monomorphized · dyn Trait = fat ptr
  orphan rules · coherence
```

## Labs

- `02-01` — Generics & `max_by_key`
- `02-02` — `impl Trait` vs `dyn Trait`
- `02-03` — Associated types (`Parser`)
- `02-04` — GAT lending windows

```bash
./scripts/run-lab.sh 02-01
```

## Checkpoint

1. When does `dyn Trait` require `Box` / a reference?
2. Why can’t `Iterator::Item` be a generic type parameter on `next` instead?
3. What problem do GATs solve that HRTB alone doesn’t?

## Standards

**PRIMARY:** [The Rust Reference](https://doc.rust-lang.org/reference/).
Track catalog: [REFERENCES.md](../REFERENCES.md).
