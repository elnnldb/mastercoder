# 05 — State & Architecture

## Where does state live?

| Kind | Examples | Tool |
|------|----------|------|
| Local UI | open/closed, draft input | `useState` |
| Local complex | multi-step wizard, sync machine | `useReducer` / XState |
| Shared client | theme, auth session | context or light store |
| Server cache | lists, details, stale data | React Query / SWR / your mini-query |

**Expert smell:** putting server lists in a global Redux store “because we might need them.”

## Context without re-render storms

- Split state context vs dispatch context
- Or store value in a ref + subscribe pattern
- Never put a huge frequently-changing object in one context consumed by a large tree

## Feature folders

Colocate by feature: `archive/`, `scans/`, `settings/` — not by type (`components/`, `hooks/`) once the app grows. Your Electron apps already push this way; make it intentional.

## State machines (lite)

Model explicit statuses: `idle | loading | success | error` as a discriminated union. Illegal transitions become type errors.

## External stores (05-03)

`useSyncExternalStore` needs `subscribe` + `getSnapshot`. Practice that contract with a tiny store — avoids context re-render storms for high-churn data.


## Diagram

```text
UI ──▶ action/event ──▶ store/reducer ──▶ state ──▶ UI
  local vs global · derived selectors
```

## Standards

**PRIMARY:** [ECMA-262](https://tc39.es/ecma262/) (ECMAScript Language Specification).
Track catalog: [REFERENCES.md](../REFERENCES.md).
