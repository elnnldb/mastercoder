import 'package:flutter_test/flutter_test.dart';
import 'package:m15_production_issues/lab_15_03_retry_budget.dart';
void main() {
  test('15-03', () {
    final r = RetryBudget(maxAttempts: 3, baseMs: 100);
    expect(r.nextDelayMs(jitter: false), 100);
    expect(r.nextDelayMs(jitter: false), 200);
    expect(r.nextDelayMs(jitter: false), 400);
    expect(r.nextDelayMs(jitter: false), isNull);
  });
}
