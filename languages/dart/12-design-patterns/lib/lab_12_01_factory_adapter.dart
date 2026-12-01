/// Lab 12-01 — Factory + adapter
///
/// **WHY:** Factory chooses an implementation behind a port; Adapter makes a
/// foreign shape (`void Function(String)`) satisfy `Logger`. Production code
/// depends on `Logger`, not console or callbacks — swap sinks without rewrites.
///
/// **WORKED EXAMPLE:** `FnLoggerAdapter(seen.add)..log('x'` → `seen == ['x']`;
/// `createLogger('console')` is a `ConsoleLogger`; `createLogger('fn', fn: …)`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

abstract class Logger {
  void log(String msg);
}

class ConsoleLogger implements Logger {
  final List<String> lines = [];
  @override
  void log(String msg) => lines.add(msg);
}

/// Adapter: adapt `void Function(String)` to Logger.
class FnLoggerAdapter implements Logger {
  FnLoggerAdapter(this._fn);
  final void Function(String) _fn;
  @override
  void log(String msg) => _fn(msg);
}

/// Factory by kind: `console` → ConsoleLogger, `fn` requires [fn].
Logger createLogger(String kind, {void Function(String)? fn}) {
  switch (kind) {
    case 'console':
      return ConsoleLogger();
    case 'fn':
      if (fn == null) {
        throw ArgumentError('fn kind requires fn callback');
      }
      return FnLoggerAdapter(fn);
    default:
      throw ArgumentError.value(kind, 'kind', 'unknown logger kind');
  }
}
