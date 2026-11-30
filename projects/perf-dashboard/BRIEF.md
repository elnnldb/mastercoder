# perf-dashboard

## Goal

Vite React app with deliberate jank → measured fixes.

## Seeds (break these)

- 5k-row unvirtualized table
- Inline object/function props defeating `memo`
- Expensive filter on every keystroke without `startTransition`

## Acceptance

- [ ] React Profiler (or performance marks) before/after
- [ ] `BEFORE_AFTER.md` with numbers
- [ ] Virtualization or windowing for the table
- [ ] Transition or deferred value for filter input
- [ ] Stable callbacks / split context where needed

## Depends

Modules 04, 06, 15.
