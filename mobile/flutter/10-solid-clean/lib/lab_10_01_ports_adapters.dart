/// Lab 10-01 — ports/adapters
///
/// **WHY:** UI/domain depending on Firebase/HTTP concrete types freezes tests
/// and swaps. Ports invert the dependency; adapters implement at the edge.
///
/// **WORKED EXAMPLE:** Greeter(MemoryUserAdapter({'1':'Ada'})).greet('1') →
/// `Hello Ada`.
///
/// **HARD MODE:** Blank fetch/greet; rewire port only blind.
abstract class UserPort {
  Future<String> fetchUser(String id);
}

class MemoryUserAdapter implements UserPort {
  MemoryUserAdapter(this.data);
  final Map<String, String> data;
  @override
  Future<String> fetchUser(String id) async {
    final name = data[id];
    if (name == null) throw StateError('missing $id');
    return name;
  }
}

class Greeter {
  Greeter(this.users);
  final UserPort users;
  Future<String> greet(String id) async => 'Hello ${await users.fetchUser(id)}';
}
