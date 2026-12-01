# 10 — Unsafe Rust & FFI

`unsafe` does not turn off the borrow checker. It unlocks **four superpowers** you must uphold:

1. Dereference raw pointers  
2. Call `unsafe` functions / methods  
3. Access/mutate `static mut`  
4. Implement `unsafe` traits (`Send`, `Sync`, …)

## Soundness contract

Every `unsafe` block needs a comment: **what invariant makes this safe?**  
Safe wrappers should make misuse *impossible* from outside (types, lifetimes, visibility).

## FFI

`#[repr(C)]`, `extern "C"`, and ABI layout matter. Never pass Rust `&str` across C ABI — use pointers + lengths. Assume C can lie.

## YAGNI

Most code never needs `unsafe`. Prefer safe abstractions. Reach for it for: FFI, performance niches, building safe primitives.


## Diagram

```text
safe Rust ──▶ unsafe { ... } ──▶ invariants
  raw ptr · transmute · FFI extern "C"
  document safety contracts
```

## Labs

- `10-01` safe buffer wrapper  
- `10-02` documented invariants  
- `10-03` `extern "C"` sketch  

## Checkpoint

1. What is unsound vs merely incorrect?
2. Why is `transmute` almost always the wrong tool?

## Standards

**PRIMARY:** [The Rust Reference](https://doc.rust-lang.org/reference/).
Track catalog: [REFERENCES.md](../REFERENCES.md).
