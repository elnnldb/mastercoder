/// Lab 15-02 — offline/partial fail
///
/// **WHY:** All-or-nothing sync leaves users stuck when one item fails.
/// Per-item ok/fail lets UI retry the failed subset.
///
/// **WORKED EXAMPLE:** [ok, throw, ok] → [ok, fail, ok].
///
/// **HARD MODE:** Blank syncAll; isolate failures without aborting blind.
enum ItemResult { ok, fail }

class BatchSync {
  Future<List<ItemResult>> syncAll(List<Future<void> Function()> items) async {
    final out = <ItemResult>[];
    for (final item in items) {
      try {
        await item();
        out.add(ItemResult.ok);
      } catch (_) {
        out.add(ItemResult.fail);
      }
    }
    return out;
  }
}
