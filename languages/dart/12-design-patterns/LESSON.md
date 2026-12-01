# 12 — Design Patterns (expert floor)

Patterns are vocabulary — use them when the shape already appeared twice.

## Mental model

```
Factory → choose implementation
Adapter → make foreign type fit port
Observer → fan-out events
Command → reify operations
Middleware → composable Handler wrappers
```

## Do This

1. Study `12-01` … `12-03` WHY/EXAMPLE headers.
2. Run `./scripts/run-lab.sh 12-01` then `12-02`, `12-03`.
3. Trace middleware: why `[prefix A, prefix B]` yields `[BAx]`.
4. HARD MODE: wipe adapter/factory/publish/execute/compose; rebuild blind.

## What You Should See

```
All tests passed!
```

Adapter records `'x'`; factory returns `ConsoleLogger` / fn sink; bus `'ping'`;
command `'ab'`; middleware `'[BAx]'`.

## Explanation (hardcore depth)

**Factory + Adapter (12-01):** `createLogger` is a seam for DI/config. `FnLoggerAdapter`
bridges callbacks to `Logger` so domain code never imports a callback type.
Adapters live at the edge; domain speaks ports.

**Observer + Command (12-02):** `EventBus.publish` fans out. Prefer sealed commands
over string opcodes when the set of operations is closed. YAGNI: don't build a bus
for one listener — a direct call is fine until fan-out appears twice.

**Middleware (12-03):** `composeMiddleware` wraps outside-in. Folding
`chain.reversed` onto `core` makes the first list entry outermost: request hits A
then B then core → body sees `BAx`. Document order (auth before logging) in the
compose call site — order bugs are silent.

## Common Mistakes

- Putting adapters inside domain packages.
- Building Observer before a second subscriber exists (YAGNI).
- Composing middleware inside-out and "fixing" tests instead of understanding order.
- Factory returning nullable `Logger?` instead of failing fast on bad kind.

## Extra Credit / Hard Mode

- Add `unsubscribe` without breaking publish-during-notify.
- Compose three middlewares and predict the string before running.
- 48h wipe of all three labs.

## Checkpoint (answer aloud)

1. Adapter vs Facade — which wraps a foreign API to a port?
2. Why does middleware compose outside-in or inside-out matter?
3. When is Command better than a plain function call?


## Diagram

```text
Intent → choose pattern → structure → tradeoffs
  Creational: Factory / Builder / Singleton*
  Structural: Adapter / Decorator / Facade
  Behavioral: Strategy / Observer / Command
  (*prefer DI over global singleton)
```

## Labs

- `12-01` — Factory + adapter
- `12-02` — Observer + command
- `12-03` — Middleware chain

```bash
./scripts/run-lab.sh 12-01
```

## Standards

**PRIMARY:** [Dart language specification](https://spec.dart.dev/DartLangSpecDraft.pdf) + [Effective Dart](https://dart.dev/effective-dart).
Track catalog: [REFERENCES.md](../REFERENCES.md).
