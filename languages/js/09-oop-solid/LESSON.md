# 09 — OOP & SOLID in TypeScript

JS is multi-paradigm. Expert programmers choose **objects where they earn their keep** (boundaries, plugins, long-lived services) and **functions where data transforms**.

## OOP that matters in TS/React

| Concept | TS reality |
|---------|------------|
| Encapsulation | private/protected fields, modules as boundaries, closures |
| Inheritance | `extends` — use sparingly; prefer composition |
| Polymorphism | interfaces + structural typing; discriminated unions often beat class hierarchies |
| Abstraction | depend on ports (`interface`), not concrete fetchers/DBs |

React components are **not** classic OOP objects. Treat UI as functions of state; put OOP in domain/services/adapters.

## SOLID (applied, not recited)

### S — Single Responsibility
One reason to change. A React page that fetches, transforms, renders, and writes files violates S. Split: API client / domain pure functions / UI.

### O — Open/Closed
Open to extension, closed to modification. Prefer strategy/plugin registration over editing a giant `switch` every time.

### L — Liskov Substitution
Subtypes must honor the contract. If `CachedScanner` cannot be used wherever `Scanner` is expected without breaking callers, the hierarchy is a lie. Prefer composition.

### I — Interface Segregation
Fat props/interfaces force clients to depend on junk. Split `ArchiveJobsApi` vs `ArchiveCleanupApi` if consumers only need one.

### D — Dependency Inversion
High-level policy depends on abstractions. Inject `fetchUser: (id) => Promise<User>` into UI — do not import a concrete Axios singleton deep in leaves.

## Class vs interface vs type

- `interface` / `type` for shapes and ports
- `class` when you need identity, lifecycle, or instanceof at runtime
- Prefer factory functions + closures unless a class clarifies invariants


## Diagram

```text
Client ──▶ Port/Interface
              │
     ┌────────┼────────┐
     ▼        ▼        ▼
  Impl A   Impl B   Mock
  (SRP: one reason to change; DIP: depend on abstractions)
```

## Checkpoint

1. Where would SOLID apply in `ArchivePage` vs the Electron archive service?
2. When is a class hierarchy worse than a discriminated union?

## Standards

**PRIMARY:** [ECMA-262](https://tc39.es/ecma262/) (ECMAScript Language Specification).
Track catalog: [REFERENCES.md](../REFERENCES.md).
