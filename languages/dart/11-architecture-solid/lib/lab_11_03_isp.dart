/// Lab 11-03 — ISP
///
/// **WHY:** Interface Segregation: clients should not depend on methods they
/// do not use. A fat `Store` with read+write+delete forces read-only callers
/// to stub writes. Split `Reader` / `Writer` so `shout` only needs `Reader`.
///
/// **WORKED EXAMPLE:** `MemoryStore()..write('ada')` then `shout(s)` → `'ADA'`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

abstract class Reader {
  String read();
}

abstract class Writer {
  void write(String data);
}

class MemoryStore implements Reader, Writer {
  String _data = '';
  @override
  String read() => _data;
  @override
  void write(String data) => _data = data;
}

/// Depend only on Reader.
String shout(Reader r) => r.read().toUpperCase();
