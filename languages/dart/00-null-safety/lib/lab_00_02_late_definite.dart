/// Lab 00-02 — late & definite assignment
///
/// **WHY:** Frameworks and DI often force two-phase init (`late`). Misuse
/// turns into `LateInitializationError` in production after a long happy path.
/// Definite assignment on locals is the safe alternative when flow analysis
/// can prove every branch assigns.
///
/// **WORKED EXAMPLE:** `bootstrap(environment: 'prod', cache: '/tmp')` then
/// `getEnvironment()` → `'prod'`; unread `late` → `LateError`;
/// `sumBranches(true)` → `3`, `sumBranches(false)` → `7`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

class Config {
  late final String env;
  late String cacheDir;

  /// Assign [env] and [cacheDir]. Both must be definitely assigned before read.
  void bootstrap({required String environment, required String cache}) {
    env = environment;
    cacheDir = cache;
  }

  /// Read [env]; throws LateError if not bootstrapped.
  String getEnvironment() {
    // Reading an uninitialized `late` throws LateError (Dart 3.13+).
    return env;
  }
}

/// Demonstrate definite assignment: return `a + b` after both are assigned
/// in branches. Do not use `late` — use locals with definite assignment.
/// When [left] is true: a=1, b=2 → 3. Otherwise: a=3, b=4 → 7.
int sumBranches(bool left) {
  int a;
  int b;
  if (left) {
    a = 1;
    b = 2;
  } else {
    a = 3;
    b = 4;
  }
  // Analyzer proves both assigned on every path — no `late`, no `?`.
  return a + b;
}
