import 'package:test/test.dart';
import 'package:m07_errors/lab_07_02_typed_result.dart';

void main() {
  test('parseIntResult', () {
    expect(parseIntResult('3'), isA<Ok<int, String>>());
    expect(parseIntResult('x'), isA<Err<int, String>>());
  });

  test('mapOk', () {
    final r = mapOk(const Ok(2), (x) => x * 4);
    expect(r.when(ok: (v) => v, err: (_) => -1), 8);
  });
}
