import 'package:test/test.dart';
import 'package:m17_security/lab_17_01_untrusted_parse.dart';

void main() {
  test('happy path', () {
    expect(parseUntrusted('a=1\nb=2'), {'a': '1', 'b': '2'});
  });

  test('reject bad line', () {
    expect(() => parseUntrusted('nope'), throwsA(isA<FormatException>()));
  });

  test('cap entries', () {
    expect(
      () => parseUntrusted('a=1\nb=2', maxEntries: 1),
      throwsA(isA<StateError>()),
    );
  });
}
