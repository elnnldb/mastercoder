/// Lab 11-01 — repository
///
/// **WHY:** Screens talking to SQLite + API duplicates caching rules.
/// Repository owns list/add; swap InMemory in tests.
///
/// **WORKED EXAMPLE:** add('a') → list() == ['a'].
///
/// **HARD MODE:** Blank list/add; keep in-memory contract blind.
abstract class NotesRepo {
  Future<List<String>> list();
  Future<void> add(String note);
}

class InMemoryNotesRepo implements NotesRepo {
  final List<String> _notes = [];
  @override
  Future<List<String>> list() async => List.unmodifiable(_notes);
  @override
  Future<void> add(String note) async {
    _notes.add(note);
  }
}
