# 19 — Browser Platform (Intl, durable storage, SSR/hydration awareness)

Hardcore front-end programmers own the **platform**, not only React APIs.

## Intl

Use `Intl.DateTimeFormat`, `Intl.NumberFormat`, `Intl.RelativeTimeFormat` — never hand-roll locale strings. Pass explicit `locale` in tests.

## IndexedDB (durable client state)

`localStorage` is sync and small. IndexedDB is async, large, structured. Wrap with a tiny promise API; never block the UI thread on big reads.

## SSR / RSC / hydration (awareness)

- SSR: HTML from server, then hydrate
- Hydration mismatch → React warns; causes: `Date.now()`, `Math.random()`, locale-only browser APIs during first render
- RSC: server components don’t ship to the client bundle — data fetching shifts

This track is client/Electron-heavy; still know why `suppressHydrationWarning` is a smell and why `useEffect` for “client-only” values exists.

## React Compiler

Optional optimize compiler that auto-memoizes where safe. Still understand manual memo for legacy and for cases the compiler skips. Do not spray `useMemo` “because compiler.”


## Diagram

```text
Browser APIs
  Intl · Storage · SSR HTML ──▶ hydrate
  progressive enhancement · capability detect
```

## Standards

**PRIMARY:** [ECMA-262](https://tc39.es/ecma262/) (ECMAScript Language Specification).
Track catalog: [REFERENCES.md](../REFERENCES.md).
