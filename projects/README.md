# Capstones

Do these after modules 00–08. Each should be a small package under this folder with its own tests.

## 1. mini-query

Build a tiny React Query:

- `useQuery({ queryKey, queryFn, staleTime })`
- In-memory cache keyed by serialized queryKey
- `invalidateQueries(prefix)`
- Deduplicate in-flight requests for the same key
- Basic `isLoading` / `isFetching` / `error` / `data`

Prove with RTL tests: mount two consumers → one network call; invalidate → refetch.

## 2. headless-select

Compound Select:

- Keyboard: arrows, Enter, Escape, typeahead optional
- ARIA combobox/listbox pattern (pick one and follow WAI-ARIA)
- Controlled + uncontrolled modes
- No CSS framework required — behavior first

## 3. perf-dashboard

A page with a deliberately slow list + charts. Profile it, fix the top 3 issues, and write `BEFORE_AFTER.md` with React Profiler timings.

## Also

| Project | Proves |
|---------|--------|
| `domain-kit` | SOLID + FP domain (no UI) |
| `observability-kit` | Errors + structured logging kit |
| `publish-kit` | Packable npm library (`exports`, semver, dry-run pack) |

## Definition of expert

Teach checkpoint questions, all labs green, ≥3 capstones with tests — including **`publish-kit`** or `domain-kit`, plus one React capstone.
