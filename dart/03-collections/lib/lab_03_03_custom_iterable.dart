/// Lab 03-03 — Custom Iterable
///
/// **WHY:** Frameworks, paging cursors, and domain ranges need custom
/// `Iterable`/`Iterator`. A broken `moveNext`/`current` contract causes
/// off-by-one bugs and empty loops that only show under for-in in production.
///
/// **WORKED EXAMPLE:** `IntRange(1, 3).toList()` → `[1, 2, 3]`;
/// `IntRange(5, 2).toList()` → `[]`; `for (n in IntRange(0, 2)) sum += n` → `3`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

/// Inclusive range iterable: start..end step 1.
class IntRange extends Iterable<int> {
  final int start;
  final int end;
  IntRange(this.start, this.end);

  @override
  Iterator<int> get iterator => _IntRangeIterator(start, end);
}

class _IntRangeIterator implements Iterator<int> {
  final int _end;
  int _current;

  // Start one before the first element so the first moveNext lands on start.
  _IntRangeIterator(int start, this._end) : _current = start - 1;

  @override
  int get current => _current;

  @override
  bool moveNext() {
    _current++;
    return _current <= _end;
  }
}
