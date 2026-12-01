# 00 — Ownership & Borrowing (expert floor)

If you cannot predict moves and borrows without compiling, you do not own Rust.

## Mental model

```
Value → single owner → move transfers ownership → drop at end of owner scope
       ↘ shared &T (aliasing, no mutation)
       ↘ unique &mut T (mutation, no aliasing)
```

## Rules that matter

1. **Move** is the default for non-`Copy` types. After move, the name is dead.
2. **Borrow checker** enforces: many `&T` XOR one `&mut T`, and borrows ≤ owner lifetime.
3. **`Copy`** is bitwise; **`Clone`** is explicit and may allocate.
4. **Slices** (`&str`, `&[T]`) are fat pointers — (ptr, len) — not owning.

## Expert habits

- Draw ownership graphs for nested structs before refactoring.
- Prefer borrowing in APIs; take `String`/`Vec` only when you need to own or mutate storage.
- Use `std::mem::take` / `replace` for partial moves out of structs.


## Diagram

```text
Value → single owner → move transfers ownership → drop
       ↘ shared &T   (aliasing, no mutation)
       ↘ unique &mut T (mutation, no aliasing)
```

## Labs

- `00-01` — Move semantics & partial moves
- `00-02` — Shared vs mutable borrows
- `00-03` — Copy vs Clone
- `00-04` — String/str slices

```bash
./scripts/run-lab.sh 00-01
# or: cargo lab 00-01
# or: make lab 00-01
```

## Lab protocol

Complete worked examples with explanations — study, break, re-type blind.
See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. Why does `let b = a` invalidate `a` for `String` but not `i32`?
2. Can you hold `&mut v[0]` and `v.push(1)` simultaneously? Why?
3. When is `Clone` a smell vs necessary?

## Standards

**PRIMARY:** [The Rust Reference](https://doc.rust-lang.org/reference/).
Track catalog: [REFERENCES.md](../REFERENCES.md).
