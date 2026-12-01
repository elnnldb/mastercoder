# 10 — Architecture & SOLID in C

SOLID maps to C via **opaque types**, **function-pointer ports**, and **narrow
headers**. Dependency inversion = depend on a vtable / callback, not a concrete `.c`.


## Diagram

```text
Client ──▶ Port/Interface
              │
     ┌────────┼────────┐
     ▼        ▼        ▼
  Impl A   Impl B   Mock
  (SRP: one reason to change; DIP: depend on abstractions)
```

## Labs

- `10-01` — SRP + DIP with opaque ports
- `10-02` — OCP strategy table

## Checkpoint

1. How do you hide a struct definition from callers?
2. Why inject a `Clock` function pointer instead of calling `time()` in domain code?
3. What does ISP look like with multiple small callback structs?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

**PRIMARY:** ISO/IEC 9899 (C11/C17) + [POSIX.1-2017](https://pubs.opengroup.org/onlinepubs/9699919799/) for systems APIs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
