/// Lab 12-03 — Middleware chain
///
/// **WHY:** Middleware wraps a core handler — auth, logging, metrics — without
/// editing the core. Order is part of the contract: wrong order silently
/// skips auth or double-logs. Production HTTP/RPC stacks are this shape.
///
/// **WORKED EXAMPLE:** `composeMiddleware([prefix('A'), prefix('B')], …)('x')`
/// → `'[BAx]'` (first in list is outermost; prefixes accumulate inward).
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

typedef Handler = String Function(String request);
typedef Middleware = Handler Function(Handler next);

Handler composeMiddleware(List<Middleware> chain, Handler core) {
  // Fold right: last middleware wraps core first; first list entry is outermost.
  return chain.reversed.fold<Handler>(core, (next, mw) => mw(next));
}

Middleware prefix(String p) => (next) => (req) => next('$p$req');
