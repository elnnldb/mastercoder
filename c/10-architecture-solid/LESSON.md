# 10 — Architecture & SOLID in C

SOLID maps to C via **opaque types**, **function-pointer ports**, and **narrow
headers**. Dependency inversion = depend on a vtable / callback, not a concrete `.c`.

## Labs

- `10-01` — SRP + DIP with opaque ports
- `10-02` — OCP strategy table

## Checkpoint

1. How do you hide a struct definition from callers?
2. Why inject a `Clock` function pointer instead of calling `time()` in domain code?
3. What does ISP look like with multiple small callback structs?
