import 'package:test/test.dart';
import 'package:m00_null_safety/lab_00_02_late_definite.dart';

void main() {
  test('bootstrap then read', () {
    final c = Config();
    c.bootstrap(environment: 'prod', cache: '/tmp');
    expect(c.getEnvironment(), 'prod');
    expect(c.cacheDir, '/tmp');
  });

  test('uninitialized late throws', () {
    final c = Config();
    // Dart 3.13+: public LateInitializationError type was removed; runtime is
    // internal LateError whose toString still starts with LateInitializationError.
    expect(
      () => c.getEnvironment(),
      throwsA(
        predicate(
          (e) =>
              e is Error &&
              e.toString().startsWith('LateInitializationError'),
        ),
      ),
    );
  });

  test('sumBranches definite assignment', () {
    expect(sumBranches(true), 3);   // a=1,b=2
    expect(sumBranches(false), 7);  // a=3,b=4
  });
}
