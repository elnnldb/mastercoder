# 10 — Design Patterns (JS/TS/React)

Patterns are **named solutions**, not goals. Use them when a smell already exists.

## Creational

| Pattern | JS/TS form |
|---------|------------|
| Factory | `createScanner(kind)` returning a port |
| Builder | fluent config objects; Zod parsers as validated builders |
| Singleton | module-level instance — OK for loggers; dangerous for request state |
| Prototype | `Object.create` / structuredClone — rare in app code |

## Structural

| Pattern | JS/TS form |
|---------|------------|
| Adapter | wrap Burp API → your domain types |
| Facade | `window.bsh.archive.*` IPC surface |
| Decorator | higher-order functions / HOCs / wrapper classes |
| Proxy | JS `Proxy`, or lazy/virtual stand-ins |
| Composite | tree of nodes (file trees, menu trees) |

## Behavioral

| Pattern | JS/TS form |
|---------|------------|
| Strategy | interchangeable algorithms (module 09) |
| Observer | EventTarget, subscriptions, React external stores |
| Command | undo stacks; queueable jobs |
| State | discriminated unions + transitions (module 05) |
| Template Method | shared algorithm, overridable steps — prefer composition |
| Chain of Responsibility | middleware pipelines |
| Mediator | event bus between features (use carefully) |
| Iterator | `Symbol.iterator` / generators |

## React-flavored

- **Container/Presentational** → hooks + view components
- **Compound components** → module 08
- **Render props / children-as-function** → largely replaced by hooks
- **Provider** → context as dependency injection

## Anti-patterns

- Pattern tourism (AbstractFactorySingletonManager)
- God Object / Big Ball of Mud
- Premature Observer buses for everything


## Diagram

```text
Intent → choose pattern → structure → tradeoffs
  Creational: Factory / Builder / Singleton*
  Structural: Adapter / Decorator / Facade
  Behavioral: Strategy / Observer / Command
  (*prefer DI over global singleton)
```

## Standards

**PRIMARY:** [ECMA-262](https://tc39.es/ecma262/) (ECMAScript Language Specification).
Track catalog: [REFERENCES.md](../REFERENCES.md).
