# mini-query

## Goal

Tiny React Query clone with tests.

## Layout

```
projects/mini-query/
  src/QueryClient.ts
  src/cache.ts
  src/useQuery.ts
  src/useQuery.test.tsx
  README.md
```

## Acceptance

- [ ] `useQuery({ queryKey, queryFn, staleTime })`
- [ ] In-memory cache by serialized queryKey
- [ ] In-flight dedupe (two mounts → one `queryFn` call)
- [ ] `invalidateQueries(prefix)` refetches active observers
- [ ] States: `isLoading` / `isFetching` / `error` / `data`
- [ ] Abort/ignore stale when key changes (module 15-01 / 03-02)

## Non-goals

Persistence, SSR dehydration, infinite queries.
