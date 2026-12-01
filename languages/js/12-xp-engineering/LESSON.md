# 12 — Extreme Programming & Engineering Practices

XP is a **delivery discipline**, not a language feature. Experts ship with feedback loops.

## XP values → daily habits

| Value | Habit in this track |
|-------|---------------------|
| Communication | Clear module boundaries, named patterns, honest PR descriptions |
| Simplicity | YAGNI — no AbstractWidgetFactory until the third use |
| Feedback | TDD/labs green, typecheck, CI, profiler |
| Courage | Delete dead code; refactor when tests protect you |
| Respect | Leave the module better than you found it |

## Core XP practices (mapped to JS/TS)

1. **Test-Driven Development** — red → green → refactor (lab 12-01)
2. **Pairing / mobbing** — with AI coach: you drive, coach reviews hypotheses
3. **Continuous integration** — `npm run check` must stay green
4. **Small releases** — thin vertical slices
5. **Refactoring** — structured, test-backed (Fowler catalog awareness)
6. **Coding standards** — one formatter (Biome/ESLint+Prettier), strict TS
7. **Collective ownership** — no “my files”
8. **Sustainable pace** — mastery > all-nighters

## Refactoring catalog (know by name)

- Extract Function / Module
- Replace Conditional with Polymorphism / Strategy
- Introduce Parameter Object
- Remove Dead Code
- Replace Magic Number with Constant

## Definition of Done (expert)

- Types strict-clean
- Tests for behavior
- No unexplained `any` / `@ts-ignore`
- Errors typed and logged at boundaries
- Perf considered if on a hot path


## Diagram

```text
Red → Green → Refactor
  ┌──────┐   ┌──────┐   ┌─────────┐
  │ fail │ → │ pass │ → │ clean   │
  └──────┘   └──────┘   └─────────┘
  Pair · CI · Small steps · Collective ownership
```

## Standards

**PRIMARY:** [ECMA-262](https://tc39.es/ecma262/) (ECMAScript Language Specification).
Track catalog: [REFERENCES.md](../REFERENCES.md).
