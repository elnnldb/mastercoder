# 07 — Testing

## Philosophy

Test **user behavior**, not implementation details.

- Prefer `getByRole` / `getByLabelText` over test ids (except non-semantic widgets).
- Prefer `userEvent` over `fireEvent`.
- Avoid testing internal state, private functions, or CSS class strings.

## What to test

- Forms validate and submit
- Loading → success / error paths
- Empty states
- Accessibility roles for interactive widgets

## What not to test

- That React works
- Snapshot walls that break on every class rename
- Third-party library internals

## Async

`findBy*` and `waitFor` are your friends. Fake timers when you own the clock.

## Lab

Build a small component with async fetch and cover the flows with RTL.


## Diagram

```text
unit (pure) ──▶ component ──▶ integration
  arrange · act · assert
  mock boundaries, not implementation
```

## Standards

**PRIMARY:** [ECMA-262](https://tc39.es/ecma262/) (ECMAScript Language Specification).
Track catalog: [REFERENCES.md](../REFERENCES.md).
