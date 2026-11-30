/// Lab 13-03 — Dart FFI plugin sketch
///
/// **WHY:** Use-after-free across FFI is undefined behavior that “works in
/// debug.” Track freed handles and refuse ops after free.
///
/// **WORKED EXAMPLE:** safestrlen(ptr5)→5; free → StateError on next strlen.
///
/// **HARD MODE:** Blank free/safestrlen; enforce freed guard blind.
class NativeHandle {
  NativeHandle(this.ptr);
  final int ptr;
  bool freed = false;
  void free() {
    freed = true;
  }
}

int safestrlen(NativeHandle h) {
  if (h.freed) throw StateError('use after free');
  return h.ptr;
}
