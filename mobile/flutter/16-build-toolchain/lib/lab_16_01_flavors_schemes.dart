/// Lab 16-01 — flavors/schemes
///
/// **WHY:** Pointing prod builds at stage APIs (or vice versa) is a classic
/// incident. FlavorConfig maps name → apiBase at the composition root.
///
/// **WORKED EXAMPLE:** dev→https://dev.api.example; prod→https://api.example;
/// unknown → ArgumentError.
///
/// **HARD MODE:** Blank flavorFrom; lock URLs without a table look-up cheat.
class FlavorConfig {
  const FlavorConfig({required this.name, required this.apiBase});
  final String name;
  final String apiBase;
}

FlavorConfig flavorFrom(String name) {
  switch (name) {
    case 'dev':
      return const FlavorConfig(name: 'dev', apiBase: 'https://dev.api.example');
    case 'prod':
      return const FlavorConfig(name: 'prod', apiBase: 'https://api.example');
    default:
      throw ArgumentError.value(name, 'name', 'unknown flavor');
  }
}
