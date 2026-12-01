# 21 — Typed Config & Feature Flags

Stringly env access fails in production at 3am. Parse once into **typed config**,
and gate risky paths behind **feature flags** with explicit defaults.

## Mental model

```
raw map/env → parse → AppConfig { … }
FlagStore.is_enabled("x", default) → bool
overrides beat defaults; missing keys use defaults
```

## Rules

- Fail fast on invalid types (bad port, empty required string).
- Defaults are part of the contract — document them in LESSON / tests.
- Flags are runtime; Cargo features are compile-time (see module 16).
- Never read env ad-hoc deep in business logic — inject config.


## Diagram

```text
env/file/flags ──▶ schema validate ──▶ typed Config
                              │
                         feature flags
                         on/off · rollout %
```

## Labs

- `21-01` — Typed config from key/value map
- `21-02` — Feature flag store with overrides

## Checkpoint

1. Why parse at boot instead of on every request?
2. What should the default be for a risky new flag?

## Standards

**PRIMARY:** [The Rust Reference](https://doc.rust-lang.org/reference/).
Track catalog: [REFERENCES.md](../REFERENCES.md).
