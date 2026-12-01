# 07 — Macros

Macros write code you would rather not. Prefer functions first; macros when you need new syntax or repetition at compile time.

## Declarative (`macro_rules!`)

- Match on token trees (`expr`, `ty`, `tt`, …).
- Hygiene: `$crate` for paths in `#[macro_export]`.
- TT munchers recurse to peel lists.

## Procedural

Derive / attribute / function-like — separate crates, `syn`/`quote`. This module only **sketches** the expansion mindset (manual trait impls).


## Diagram

```text
macro_rules!  (MRT)     proc macros
  match tokens           derive / attr / function
  hygiene · tt munchers
```

## Labs

- `07-01` — `hashmap!` → helper
- `07-02` — `count_exprs!` TT muncher
- `07-03` — manual “derive” (`Named`)

```bash
./scripts/run-lab.sh 07-01
```

## Checkpoint

1. Why must `#[macro_export]` macros use `$crate::`?
2. When is a macro a smell vs an API?

## Standards

**PRIMARY:** [The Rust Reference](https://doc.rust-lang.org/reference/).
Track catalog: [REFERENCES.md](../REFERENCES.md).
