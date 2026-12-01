import 'package:test/test.dart';
import 'package:m13_functional_deep/lab_13_02_option_result_fp.dart';

void main() {
  test('optionMap', () {
    expect(optionMap(const Some(2), (x) => x * 3), isA<Some<int>>());
    expect(optionMap(const None<int>(), (x) => x), isA<None<int>>());
  });

  test('optionAndThen', () {
    final r = optionAndThen<int, int>(const Some(2), (x) => Some(x + 1));
    expect((r as Some<int>).value, 3);
  });
}
