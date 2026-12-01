import 'package:test/test.dart';
import 'package:m07_errors/lab_07_03_cause_chains.dart';

void main() {
  test('wrap', () {
    final e = wrap('outer', FormatException('inner'));
    expect(e.message, 'outer');
    expect(e.cause, isA<FormatException>());
  });

  test('causeDepth', () {
    final e = AppException('a', cause: AppException('b', cause: 'c'));
    expect(causeDepth(e), 2);
  });
}
