import 'package:test/test.dart';
import 'package:m07_errors/lab_07_01_exception_vs_error.dart';

void main() {
  test('parseNotFound is Exception', () {
    expect(parseNotFound('x'), isA<Exception>());
  });

  test('unreachableState is Error', () {
    expect(unreachableState('nope'), isA<Error>());
  });

  test('classify', () {
    expect(classify(Exception('e')), 'exception');
    expect(classify(StateError('e')), 'error');
    expect(classify(42), 'other');
  });
}
