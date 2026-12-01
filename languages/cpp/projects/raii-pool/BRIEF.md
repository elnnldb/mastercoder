# raii-pool

## Goal

Fixed-size resource pool with RAII leases that return resources on scope exit.

## Layout

```
projects/raii-pool/
  CMakeLists.txt   # or Makefile
  include/pool.hpp
  src/pool.cpp
  tests/pool_test.cpp
```

## Acceptance

- [ ] Acquire returns a lease; destructor returns resource to pool
- [ ] Exhausted pool fails cleanly (optional wait with timeout)
- [ ] Move-only leases (no double-return)
- [ ] Tests cover acquire/release under threads (optional) or single-thread stress

## Non-goals

Full async executor, lock-free freelist.

## Depends

Modules 01, 05.
