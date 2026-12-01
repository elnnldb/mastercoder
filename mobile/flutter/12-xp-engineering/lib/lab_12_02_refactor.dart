/// Lab 12-02 — refactor
///
/// **WHY:** Parallel bools (`loading`/`error`/`data`) allow `loading && error`.
/// Refactor toward exclusive status labels used by UI.
///
/// **WORKED EXAMPLE:** idle → start → loading → succeed → `data:x`; fail → `error`.
///
/// **HARD MODE:** Blank methods; keep statusLabel invariants blind.
class LegacyLoad {
  bool loading = false;
  bool error = false;
  String? data;

  void start() {
    loading = true;
    error = false;
    data = null;
  }

  void succeed(String v) {
    loading = false;
    error = false;
    data = v;
  }

  void fail() {
    loading = false;
    error = true;
    data = null;
  }

  String get statusLabel {
    if (loading) return 'loading';
    if (error) return 'error';
    if (data != null) return 'data:$data';
    return 'idle';
  }
}
