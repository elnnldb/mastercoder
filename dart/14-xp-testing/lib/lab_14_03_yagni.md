# Lab 14-03 — YAGNI written answers

1. Describe a time (real or hypothetical Dart API) where a pattern was added too early.
2. What signal is the *second* real use?
3. Cross out one abstraction in a design you like — what still works?

Keep it concrete. No buzzwords without examples.

## Answers

1. Early EventBus: a CLI tool had one listener for "job done." We shipped a full
   observer bus with priority, filters, and unsubscribe tokens. Six months later
   still one subscriber. A direct callback on `JobRunner` would have been enough;
   the bus added indirection and made stack traces worse during outages.

2. The second real use is when a *different* call site needs the same seam for a
   *different* reason — e.g. a second pricing rule that cannot share the first
   `if`, or a second log sink that is not console. One use is speculation; two
   uses prove the shape and justify extracting Strategy/Adapter.

3. Cross out the middleware framework in a tiny HTTP kit that only needs auth +
   handler. Keep `Handler` typedef and one `withAuth(Handler)` wrapper function.
   Logging can stay a three-line call inside the handler until a third cross-cutting
   concern appears. Tests and the happy path still work; complexity drops.
