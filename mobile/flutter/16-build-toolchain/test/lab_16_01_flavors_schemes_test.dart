import 'package:test/test.dart';
import 'package:m16_build_toolchain/lab_16_01_flavors_schemes.dart';
void main() {
  test('16-01', () {
    expect(flavorFrom('dev').apiBase, 'https://dev.api.example');
    expect(flavorFrom('prod').apiBase, 'https://api.example');
    expect(() => flavorFrom('nope'), throwsA(isA<ArgumentError>()));
  });
}
