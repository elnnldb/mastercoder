# 08 — Threads, Sync & Channels

Concurrency without data races is a **type-system feature** (`Send` / `Sync`), not a runtime hope.

## Mental model

```
Send  → can transfer ownership across threads
Sync  → can share &T across threads (T: Sync ⇒ &T: Send)
```

`Rc` is neither Send nor Sync. `Arc` is both (when inner is). `Mutex<T>` makes `T` shareable by serializing access.

## Tools

| Tool | Use |
|------|-----|
| `Mutex` / `RwLock` | Shared mutable state |
| `mpsc` / crossbeam | Message passing (prefer over shared mut when possible) |
| atomics | Counters, flags — pick `Ordering` deliberately |
| scoped threads | Borrow stack data without `'static` |

## Expert habits

- Prefer channels for ownership transfer of work items.
- Hold locks for short critical sections only.
- `parking_lot` / `tokio::sync` later — first master std.


## Diagram

```text
thread::spawn · channel (mpsc)
  Arc<Mutex<T>> / RwLock / atomics
  Send + Sync bounds gate sharing
```

## Labs

- `08-01` … `08-04`

## Checkpoint

1. Why is `Rc<RefCell<T>>` not `Send`?
2. When is `RwLock` worse than `Mutex`?

## Standards

**PRIMARY:** [The Rust Reference](https://doc.rust-lang.org/reference/).
Track catalog: [REFERENCES.md](../REFERENCES.md).
