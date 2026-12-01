# domain-kit

## Goal

Pure domain crate with trait ports — zero tokio/reqwest/sqlx in core.

## Layout

```
projects/domain-kit/
  Cargo.toml
  src/lib.rs
  src/model.rs
  src/ports.rs
  src/services.rs
  tests/domain.rs
```

## Acceptance

- [ ] Domain types + invariants (newtypes / parse constructors)
- [ ] `trait` ports for persistence / clock
- [ ] In-memory adapter for tests
- [ ] Service functions are pure w.r.t. ports (inject deps)
- [ ] No network/filesystem deps in the core package

## Non-goals

HTTP server, real DB driver (adapter may live in a separate example crate).

## Depends

Modules 11, 13.
