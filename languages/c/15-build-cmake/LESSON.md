# 15 — Build & CMake

Feature macros toggle optional code. CMake (or Make) encodes targets, includes,
and install rules. Labs stay self-contained — no network fetches.


## Diagram

```text
CMakeLists ──▶ configure ──▶ generate ──▶ build
                    │              │
                 options        ninja/make
                 find_package   install/export
```

## Labs

- `15-01` — Feature macros
- `15-02` — Multi-file CMake layout sketch (compiles as one TU demo + ships CMakeLists)

## Checkpoint

1. Why prefer `target_include_directories` over global `-I`?
2. What is a feature macro vs a runtime flag?
3. Why separate PUBLIC vs PRIVATE link deps?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

**PRIMARY:** ISO/IEC 9899 (C11/C17) + [POSIX.1-2017](https://pubs.opengroup.org/onlinepubs/9699919799/) for systems APIs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
