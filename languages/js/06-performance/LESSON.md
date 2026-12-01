# 06 — Performance

Measure first. Guessing is how you get `useMemo` everywhere and still jank.

## Tools

- React Profiler (commit duration, why did this render?)
- Chrome Performance panel
- `why-did-you-render` sparingly in dev

## When memo helps

- Child is **expensive** AND
- Parent re-renders often AND
- Props are stable (or carefully equal)

If props are new objects every render, `memo` does nothing. Stabilize with careful state design before wrapping.

## Lists

For thousands of rows: windowing (virtualize). Do not memo your way out of mounting 20k DOM nodes.

## Bundle discipline

- Route-level `lazy` + Suspense
- Avoid accidental whole-library imports
- Know your Electron/renderer split — keep Node APIs out of the renderer bundle

## Lab ethos

Implement a tiny virtualization sketch, a memo example where stability matters, and **06-03** judgment calls (compiler vs stabilize props vs virtualize vs off-main).


## Diagram

```text
measure first (profiler)
  reduce renders · memoize carefully
  bundle size · lazy load · virtualize lists
```

## Standards

**PRIMARY:** [ECMA-262](https://tc39.es/ecma262/) (ECMAScript Language Specification).
Track catalog: [REFERENCES.md](../REFERENCES.md).
