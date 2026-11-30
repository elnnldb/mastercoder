/// Lab 15-02 — Batch partial fail
///
/// **WHY:** `Future.wait` / all-or-nothing batch APIs turn one bad item into a false
/// whole-job failure (or worse: catch-all success). Production batches settle per item
/// so operators can retry only the failures.
///
/// **WORKED EXAMPLE:** items `[1,2,3]`, work doubles except `2` throws →
/// `[ItemOk(10), ItemFail(...), ItemOk(30)]`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

sealed class ItemOutcome<T> {}

class ItemOk<T> extends ItemOutcome<T> {
  final T value;
  ItemOk(this.value);
}

class ItemFail<T> extends ItemOutcome<T> {
  final Object error;
  ItemFail(this.error);
}

/// Process each item; never fail the batch wholesale.
Future<List<ItemOutcome<R>>> settleAll<T, R>(
  List<T> items,
  Future<R> Function(T) work,
) async {
  final out = <ItemOutcome<R>>[];
  for (final item in items) {
    try {
      out.add(ItemOk(await work(item)));
    } catch (e) {
      // Capture per-item failure; continue the batch.
      out.add(ItemFail(e));
    }
  }
  return out;
}
