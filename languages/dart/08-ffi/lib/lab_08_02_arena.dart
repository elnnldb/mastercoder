/// Lab 08-02 — Arena / allocator
///
/// **WHY:** Ad-hoc malloc/free across an FFI call graph double-frees and leaks.
/// Arenas bump-allocate for a request/scope then `freeAll` once — the pattern
/// behind `package:ffi` Arena and native request lifetimes.
///
/// **WORKED EXAMPLE:** alloc 8 → 0, alloc 8 → 8, used 16; overflow throws
/// `StateError`; `freeAll` resets used to 0.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

/// Tiny arena: allocate sequential addresses; freeAll resets.
class Arena {
  int _next = 0;
  final int capacity;
  Arena(this.capacity);

  /// Allocate [size] bytes; throw StateError if exceeds capacity.
  int alloc(int size) {
    if (_next + size > capacity) {
      throw StateError('arena overflow: need $size, used $_next/$capacity');
    }
    final addr = _next;
    _next += size;
    return addr;
  }

  void freeAll() {
    // Bulk free — no per-allocation free list in this sketch.
    _next = 0;
  }

  int get used => _next;
}
