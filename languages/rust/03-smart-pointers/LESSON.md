# 03 — Smart Pointers & Interior Mutability

Ownership is unique — until you need sharing, deferred init, or mutate through `&self`.

## Toolkit

| Type | Role |
|------|------|
| `Box<T>` | Heap, recursive types, ownership transfer |
| `Rc<T>` | Single-thread shared ownership |
| `Arc<T>` | Cross-thread shared ownership |
| `Cell<T>` | `Copy` interior mut via `&self` |
| `RefCell<T>` | Runtime borrow flags for `&` / `&mut` |
| `OnceLock<T>` | Thread-safe one-time init |

## Drop

Drop runs in reverse order of declaration for fields; `Box` drops contents then frees. Draw graphs when debugging leaks / double-frees in `unsafe` wrappers.

## Expert habits

- `Rc` + `RefCell` is single-threaded “shared mut” — not a concurrency fix.
- Prefer `OnceLock` over `lazy_static` for new code.
- Runtime borrow panics in `RefCell` are bugs — treat like data races.


## Diagram

```text
Box<T> heap sole owner
Rc/Arc  shared ownership (refcount)
RefCell/Mutex  interior mutability
```

## Labs

- `03-01` — Box, Drop order, cons list
- `03-02` — Rc + Arc across threads
- `03-03` — Cell / RefCell
- `03-04` — OnceLock (test-local slot)

## Checkpoint

1. Why is `Rc` not `Send`?
2. What does `borrow_mut` panic mean in production?

## Standards

**PRIMARY:** [The Rust Reference](https://doc.rust-lang.org/reference/).
Track catalog: [REFERENCES.md](../REFERENCES.md).
