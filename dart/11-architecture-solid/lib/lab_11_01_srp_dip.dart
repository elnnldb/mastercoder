/// Lab 11-01 — SRP + DIP ports
///
/// **WHY:** Application services must depend on ports (`UserRepository`), not
/// concrete stores. DIP lets you swap InMemory / SQL / HTTP adapters without
/// rewriting greeters — and lets tests inject fakes without a database.
///
/// **WORKED EXAMPLE:** `Greeter(InMemoryUserRepository({'1':'Ada'})).greet('1')`
/// → `'Hello, Ada'`; unknown id → `'Hello, stranger'`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

abstract class UserRepository {
  Future<String?> findName(String id);
}

class InMemoryUserRepository implements UserRepository {
  final Map<String, String> store;
  InMemoryUserRepository(this.store);

  @override
  Future<String?> findName(String id) async => store[id];
}

/// Application service depends on port, not concrete store.
class Greeter {
  Greeter(this._repo);
  final UserRepository _repo;

  Future<String> greet(String id) async {
    final name = await _repo.findName(id);
    // Null from the port = unknown user, not a thrown Exception.
    return 'Hello, ${name ?? 'stranger'}';
  }
}
