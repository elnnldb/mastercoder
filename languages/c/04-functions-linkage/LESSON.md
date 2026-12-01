# 04 — Functions & Linkage

`static` at file scope means internal linkage. Function pointers are how C does
runtime polymorphism without classes.

## Mental model

```
external linkage  →  one symbol across TUs (default for non-static functions)
internal linkage  →  static — invisible to linker from other TUs
fn pointer        →  address of code + calling convention
```


## Diagram

```text
translation unit A          translation unit B
  static f() (internal)       extern g() (external)
  ─────────                   ─────────
link: resolve symbols → one definition (ODR-ish)
  header: declarations · .c: definitions
```

## Labs

- `04-01` — static helpers & encapsulation
- `04-02` — Function pointers / callbacks

## Checkpoint

1. Why put helpers in `.c` as `static` instead of in the header?
2. What is the type of `qsort`'s comparator?
3. When does `inline` without `static` cause duplicate-symbol issues?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

**PRIMARY:** ISO/IEC 9899 (C11/C17) + [POSIX.1-2017](https://pubs.opengroup.org/onlinepubs/9699919799/) for systems APIs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
