/// Lab 00-03 — Records & patterns
///
/// **WHY:** Records kill anonymous DTO classes for multi-return APIs; patterns
/// kill brittle `is`/`as` ladders. Production parsers and switch exhaustiveness
/// get shorter and safer when you destructure at the call site.
///
/// **WORKED EXAMPLE:** `minMax([3, 1, 4])` → `(1, 4)`;
/// `formatPerson((name: 'Ada', age: 36))` → `'Ada:36'`;
/// `coerceInt(7)` → `7`, `coerceInt('9')` → `9`, `coerceInt(true)` → FormatException.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

/// Return a record `(min, max)` for a non-empty list.
(int, int) minMax(List<int> xs) {
  var min = xs.first;
  var max = xs.first;
  for (final x in xs) {
    if (x < min) min = x;
    if (x > max) max = x;
  }
  return (min, max);
}

/// Destructure a named record `{required String name, required int age}`
/// into `"$name:$age"`.
String formatPerson(({String name, int age}) person) {
  final (:name, :age) = person;
  return '$name:$age';
}

/// Pattern-match: if [value] is `int` return it; if `String` parse it;
/// otherwise throw FormatException.
int coerceInt(Object value) {
  switch (value) {
    case int n:
      return n;
    case String s:
      final n = int.tryParse(s);
      if (n == null) {
        throw FormatException('not an int string', s);
      }
      return n;
    default:
      throw FormatException('cannot coerce to int', value);
  }
}
