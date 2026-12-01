/// Lab 08-03 — Safe wrapper contract
///
/// **WHY:** Raw addresses in public APIs invite use-after-free and double-free.
/// Safe wrappers own the lifetime: create non-null, `free` exactly once, throw
/// `StateError` on reuse. This is the Dart side of every production FFI binding.
///
/// **WORKED EXAMPLE:** `NativeHandle.create(42).address` → 42; after `free()`,
/// `isFreed` true; `address` and second `free()` throw `StateError`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO
//
// Safety contract: never expose raw addresses; free exactly once.

class NativeHandle {
  int? _addr;
  NativeHandle._(this._addr);

  factory NativeHandle.create(int addr) {
    if (addr == 0) throw ArgumentError('null handle');
    return NativeHandle._(addr);
  }

  bool get isFreed => _addr == null;

  /// Free; second call throws StateError.
  void free() {
    if (_addr == null) {
      throw StateError('NativeHandle already freed');
    }
    // Drop the address — real code would call the native free here first.
    _addr = null;
  }

  /// Use address or throw if freed.
  int get address {
    final a = _addr;
    if (a == null) {
      throw StateError('NativeHandle use-after-free');
    }
    return a;
  }
}
