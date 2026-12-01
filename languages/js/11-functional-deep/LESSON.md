# 11 — Functional Programming (deep)

FP in JS/TS is pragmatic: **pure cores, impure edges** — not Haskell cosplay.

## Pillars

1. **Pure functions** — same input → same output; no hidden I/O/mutation
2. **Immutability** — new values instead of changing old ones
3. **Composition** — small functions pipe into pipelines
4. **Higher-order functions** — functions as values (`map`, `filter`, decorators)
5. **Declarative data transform** — say *what*, not *how to loop*

## Algebraic habits

- Discriminated unions as sum types
- `Result` / `Option` instead of null soup (module 02)
- Exhaustive matching (`assertNever`)

## Recursion & transducers (awareness)

Prefer iteration for deep lists in JS (stack limits). Know that reducers can fuse map/filter (transducers) when perf matters.

## FP ↔ React

- Render should be a pure function of props/state
- Reducers are pure
- Effects are the impurity boundary
- Selectors (`(state) => viewModel`) stay pure

## Extreme Programming overlap

FP makes **refactoring** safer (XP value): pure functions are trivially testable and movable. That is why FP + TDD reinforce each other.


## Diagram

```text
value ──▶ map ──▶ filter ──▶ fold → result
  pure f(x) · compose g∘f · immutable data
  effects at the edges, not in the core
```

## Standards

**PRIMARY:** [ECMA-262](https://tc39.es/ecma262/) (ECMAScript Language Specification).
Track catalog: [REFERENCES.md](../REFERENCES.md).
