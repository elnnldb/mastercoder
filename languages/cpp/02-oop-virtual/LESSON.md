# 02 — OOP & Virtual Dispatch (expert floor)

If you pass polymorphic types by value, you will slice — and ship the bug.

## Mental model

```
Animal* / Animal&  → dynamic dispatch via vtable
Animal by value    → slice: only base subobject survives
```

## Rules that matter

1. Polymorphic use needs **pointer or reference** to base.
2. Bases with virtual functions need a **virtual destructor**.
3. Pure interfaces (`= 0`) are ports — inject fakes in tests (DIP).
4. `override` catches signature drift at compile time.


## Diagram

```text
Base* p = &Derived{};
p->f();  ──▶ vptr ──▶ vtable ──▶ Derived::f
  static type vs dynamic type · override · final
```

## Labs

- `02-01` — Virtual dispatch vs slicing
- `02-02` — Pure interface + override

```bash
make lab LAB=02-01
```

## Checkpoint

1. Why does `speak_by_value(Dog{})` return `"???"`?
2. Why must `Animal`'s destructor be virtual if deleted via `Animal*`?
3. How does an abstract `Notifier` enable testing without I/O?

## Standards

**PRIMARY:** ISO/IEC 14882 (C++20) + [C++ Core Guidelines](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines).
Track catalog: [REFERENCES.md](../REFERENCES.md).
