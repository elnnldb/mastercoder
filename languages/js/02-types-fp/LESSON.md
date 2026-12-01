# 02 — Types & Functional Style

TypeScript at expert level encodes **invariants**. FP habits reduce mutation bugs without dogma.

## Advanced types you must own

- Conditional types: `T extends U ? X : Y`
- `infer` in conditionals
- Mapped + key remapping: `{ [K in keyof T as ...] }`
- `satisfies` vs annotation
- Discriminated unions for UI/state machines
- Branded types for IDs (`UserId`, `ScanId`) so you cannot pass the wrong string

## Result / Option discipline

Throwing is fine at boundaries. Inside domain logic, prefer:

```ts
type Result<T, E> = { ok: true; value: T } | { ok: false; error: E }
```

This mirrors patterns you already use in Electron IPC (`res.ok`). Make it a habit in pure modules.

## Immutability

- Structural sharing mentally: change → new reference for changed path only
- Prefer `map`/`filter`/`toSorted` over mutating in place
- When you must mutate (perf), isolate it behind a pure API

## Composition

Small pure functions → pipelines. Side effects at the edges (I/O, React setState).


## Diagram

```text
primitive | object
  map/filter/reduce pipelines
  immutability · pure functions · compose
```

## Standards

**PRIMARY:** [ECMA-262](https://tc39.es/ecma262/) (ECMAScript Language Specification).
Track catalog: [REFERENCES.md](../REFERENCES.md).
