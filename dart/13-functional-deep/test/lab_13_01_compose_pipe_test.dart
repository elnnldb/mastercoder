import 'package:test/test.dart';
import 'package:m13_functional_deep/lab_13_01_compose_pipe.dart';

void main() {
  test('compose g∘f', () {
    final f = compose<int, int, String>((n) => 'n=$n', (x) => x + 1);
    expect(f(1), 'n=2');
  });

  test('pipe f then g', () {
    final f = pipe<int, int, String>((x) => x + 1, (n) => 'n=$n');
    expect(f(1), 'n=2');
  });
}
