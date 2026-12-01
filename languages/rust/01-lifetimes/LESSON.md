# 01 — Lifetimes & Advanced References

Lifetimes are **regions of validity**, not "how long data lives in wall-clock time."

## Elision rules (know cold)

1. Each elided input gets its own lifetime.
2. If one input `&`, that lifetime is assigned to all elided outputs.
3. If `&self` / `&mut self`, its lifetime is assigned to all elided outputs.

When elision fails, annotate. When annotations proliferate, reconsider ownership (`String` vs `&str`).

## HRTB

`for<'a> Fn(&'a T)` means: works for *all* lifetimes — needed when a closure is applied to borrows that do not outlive the call.

## `'static`

Means "can live for the rest of the program," not "lives forever on the heap." Owned `String` can be `'static` only if leaked / in a static. Prefer owned storage in structs over `'static` escape hatches.


## Diagram

```text
'a: region where references are valid
  fn f<'a>(x: &'a T) -> &'a U
  borrow must not outlive owner
```

## Labs

- `01-01` — Elision
- `01-02` — Structs holding references
- `01-03` — HRTB
- `01-04` — `'static` vs owned

```bash
./scripts/run-lab.sh 01-01
```

## Checkpoint

1. Why do two input borrows often force a shared lifetime parameter?
2. When is `'static` a lie you tell yourself to silence the compiler?

## Standards

**PRIMARY:** [The Rust Reference](https://doc.rust-lang.org/reference/).
Track catalog: [REFERENCES.md](../REFERENCES.md).
