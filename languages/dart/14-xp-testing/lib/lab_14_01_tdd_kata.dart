/// Lab 14-01 — TDD kata
///
/// **WHY:** FizzBuzz is a discipline rep — red → green → refactor — not a
/// puzzle. Production habits (one failing test, tiny steps, no speculative
/// abstraction) are trained here before you touch legacy money code.
///
/// **WORKED EXAMPLE:** `fizzBuzz(1)`→`'1'`, `(3)`→`'Fizz'`, `(5)`→`'Buzz'`,
/// `(15)`→`'FizzBuzz'`; `fizzBuzzRange(1,5)` →
/// `['1','2','Fizz','4','Buzz']`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

/// TDD kata: FizzBuzz classic.
String fizzBuzz(int n) {
  // Check 15 before 3/5 so FizzBuzz wins on multiples of both.
  if (n % 15 == 0) return 'FizzBuzz';
  if (n % 3 == 0) return 'Fizz';
  if (n % 5 == 0) return 'Buzz';
  return '$n';
}

List<String> fizzBuzzRange(int from, int to) =>
    [for (var i = from; i <= to; i++) fizzBuzz(i)];
