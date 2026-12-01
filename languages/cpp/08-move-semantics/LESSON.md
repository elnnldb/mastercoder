# 08 — Move Semantics (expert floor)

Moves transfer resources; moved-from objects must remain destructible.

## Mental model

```
Copy  = duplicate resources
Move  = steal resources, leave source empty-but-valid
forward = preserve lvalue/rvalue-ness into the next call
```

## Rules that matter

1. **Rule of Five**: destructor, copy ctor, copy assign, move ctor, move assign — audit together.
2. Prefer **Rule of Zero** when members already manage resources (`unique_ptr`, containers).
3. **`std::forward<T>(t)`** only on forwarding references (`T&&` in a deduced context).
4. Moved-from: assignable + destructible; do not assume other invariants unless documented.


## Diagram

```text
T a = std::move(b);  // steal resources from b
  lvalue & · rvalue && · move ctor/assign
  after move: b valid but unspecified
```

## Labs

- `08-01` — Move ctor / assign / Rule of Five
- `08-02` — Perfect forwarding wrapper

```bash
make lab LAB=08-01
```

## Checkpoint

1. Why does copy-and-swap give a strong exception guarantee for copy assign?
2. What is wrong with `f(std::forward<T>(t))` when `T` is not deduced?
3. When should you `= default` moves instead of hand-writing them?

## Standards

**PRIMARY:** ISO/IEC 14882 (C++20) + [C++ Core Guidelines](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines).
Track catalog: [REFERENCES.md](../REFERENCES.md).
