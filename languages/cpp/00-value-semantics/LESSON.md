# 00 — Value Semantics (expert floor)

If you cannot predict copy vs assign vs move without compiling, you do not own C++.

## Mental model

```
Value → independent copy (copy ctor) OR mutate existing (operator=)
Expression → lvalue (has identity/name) | rvalue (temporary / moved-from candidate)
```

## Rules that matter

1. **Copy** constructs a new object; **assignment** overwrites an existing one (handle self-assign).
2. **Value categories** drive overload resolution (`T&` vs `T&&`).
3. A **named** object is an lvalue even after `std::move` was applied earlier — the name still exists.
4. Prefer **pass by value** only when you need a mutable local copy or to sink; otherwise `const T&` / forwarding refs.

## Expert habits

- Draw object graphs before refactoring APIs that take `T` vs `T&&`.
- Count ctor/assign side effects in tests when teaching juniors.
- Treat `std::move` as a cast, not a verb that “moves now.”


## Diagram

```text
T a = b;   // copy (or move if rvalue)
  values own state · copy/move/destroy define meaning
  prefer value types; pointers/refs for identity
```

## Labs

- `00-01` — Copy vs assignment vs identity
- `00-02` — lvalue / rvalue / value categories

```bash
make lab LAB=00-01
# or: ./scripts/run-lab.sh 00-01
```

## Lab protocol

Complete worked examples with explanations — study, break, re-type blind.
See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. Why does `Point b = a` call the copy ctor but `b = a` call `operator=`?
2. Why is `classify(std::move(s))` an rvalue binding while `s` remains usable afterward?
3. When is pass-by-value a feature (sink) vs a footgun (accidental copies)?

## Standards

**PRIMARY:** ISO/IEC 14882 (C++20) + [C++ Core Guidelines](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines).
Track catalog: [REFERENCES.md](../REFERENCES.md).
