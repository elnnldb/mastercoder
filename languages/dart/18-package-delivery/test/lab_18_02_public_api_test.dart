import 'package:test/test.dart';
import 'package:m18_package_delivery/lab_18_02_public_api.dart';

void main() {
  test('minimized', () {
    final s = ApiSurface({'Foo', '_Bar', 'pkg.impl.X', 'Baz'}).minimized();
    expect(s.contains('Foo'), isTrue);
    expect(s.contains('Baz'), isTrue);
    expect(s.contains('_Bar'), isFalse);
    expect(s.contains('pkg.impl.X'), isFalse);
  });
}
