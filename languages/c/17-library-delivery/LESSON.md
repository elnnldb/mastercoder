# 17 — Library Delivery

Public headers are a contract. Version macros, opaque types, and minimal `extern`
surface keep upgrades safe. Think ABI, not just API.


## Diagram

```text
src ──▶ build ──▶ package ──▶ registry
                 │         │
              version    API surface
              semver     (public vs internal)
```

## Labs

- `17-01` — API versioning
- `17-02` — Header hygiene / ABI surface

## Checkpoint

1. What is an ABI break vs a source-compatible change?
2. Why avoid exposing struct layouts in public headers?
3. When do you bump major vs minor vs patch?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

**PRIMARY:** ISO/IEC 9899 (C11/C17) + [POSIX.1-2017](https://pubs.opengroup.org/onlinepubs/9699919799/) for systems APIs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
