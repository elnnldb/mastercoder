# 04 — React Advanced

## Concurrent features

- **`useTransition`**: mark updates as non-urgent (typing stays snappy while filtering a huge list).
- **`useDeferredValue`**: defer a derived value so the urgent render can finish first.
- **Suspense**: declarative loading boundaries for lazy components / data (with a compatible cache).

Urgent updates (typing, clicking) should not wait on heavy renders. That is the expert UX bar.

## Refs

- `useRef` for mutable boxes that do **not** trigger re-render.
- DOM refs for focus, scroll, measure.
- `useImperativeHandle` sparingly — escape hatch for parent→child commands.

## Custom hooks

A custom hook is a **reusable stateful abstraction**, not a junk drawer.

Good: `useAbortableFetch`, `useMediaQuery`, `usePrevious`
Bad: `useAppGodObject` that returns 40 fields

Name hooks after **behavior**, return stable APIs, document cleanup semantics.

## Portals

`createPortal` for modals/tooltips that must escape overflow/stacking contexts — still React-owned events.

## Lab 04-04

Practice `createPortal` + `Suspense`/`use(promise)` with a deferred resource — the loading fallback must appear while the promise is pending.


## Diagram

```text
Context · memo · Suspense · portals
  render phase vs commit phase
  concurrent features · transitions
```

## Standards

**PRIMARY:** [ECMA-262](https://tc39.es/ecma262/) (ECMAScript Language Specification).
Track catalog: [REFERENCES.md](../REFERENCES.md).
