# 01 — Pointers & Memory

A pointer is an address plus a type that says how to interpret the bytes.

## Mental model

```
object  ←── &obj ──  pointer value (address)
  ↑                     │
  └── *p ───────────────┘  dereference
```

## Rules that matter

1. `&x` yields a pointer to `x`; `*p` accesses the object `p` points at.
2. Pointer arithmetic scales by `sizeof(*p)`.
3. Aliasing through incompatible types can be UB (see module 09).
4. A null pointer must not be dereferenced; check at boundaries.


## Diagram

```text
  stack                     heap
┌─────────┐              ┌─────────┐
│  int x  │◀── &x ── ptr │  block  │
│  ptr ───┼──────────────▶│  ...    │
└─────────┘              └─────────┘
  *ptr = value · ptr++ moves by sizeof(*ptr)
```

## Labs

- `01-01` — Pointer basics & swap
- `01-02` — Pointer arithmetic & aliasing

```bash
make lab ID=01-01
```

## Checkpoint

1. Why does `swap(int a, int b)` fail to swap the caller's variables?
2. What does `p + 1` mean for `int *p` vs `char *p`?
3. When is `void *` useful vs dangerous?

## Standards

**PRIMARY:** ISO/IEC 9899 (C11/C17) + [POSIX.1-2017](https://pubs.opengroup.org/onlinepubs/9699919799/) for systems APIs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
