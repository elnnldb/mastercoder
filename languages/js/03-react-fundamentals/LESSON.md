# 03 — React Fundamentals (deep)

You already use hooks. This module is about the **render model**, not JSX syntax.

## Render ≠ commit

1. **Render** (pure-ish): compute the next UI description (VDOM / JSX result).
2. **Commit**: apply DOM updates, run layout effects, then passive effects.

Calling `setState` schedules a re-render. React may **batch** updates. In React 18+, batching happens across timeouts/promises too.

## Rules of hooks (why they exist)

Hooks are indexed calls on a fiber. Conditional hooks break the index → corrupted state. Mental model: each component instance has an ordered hook list.

## State vs derived values

```tsx
// BAD — duplicate state
const [items, setItems] = useState([])
const [count, setCount] = useState(0) // synced via effect — smell

// GOOD
const count = items.length
```

If you can compute it during render from existing state/props, **do not** store it.

## Effects

`useEffect` = synchronize with an **external system** (network, DOM APIs, subscriptions, non-React widgets).

Not for:
- transforming data for render
- resetting state when props change (prefer `key` or derive)

Always clean up subscriptions and abort in-flight work.

## Controlled inputs

One source of truth. Prefer controlled for complex forms; uncontrolled + refs for simple “read on submit.”


## Diagram

```text
props/state ──▶ render ──▶ VDOM reconcile ──▶ DOM
  components · hooks order · one-way data
```

## Standards

**PRIMARY:** [ECMA-262](https://tc39.es/ecma262/) (ECMAScript Language Specification).
Track catalog: [REFERENCES.md](../REFERENCES.md).
