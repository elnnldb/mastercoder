import 'package:test/test.dart';
import 'package:m15_production_issues/lab_15_03_retry_jitter.dart';

void main() {
  test('retry eventually succeeds', () async {
    var n = 0;
    final r = await retryWithBudget(() async {
      n++;
      if (n < 3) throw StateError('flaky');
      return 42;
    }, budget: 5);
    expect(r, 42);
  });

  test('budget exhausted', () async {
    expect(
      () => retryWithBudget(() async => throw StateError('x'), budget: 2),
      throwsA(isA<StateError>()),
    );
  });
}
