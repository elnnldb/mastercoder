import 'package:test/test.dart';
import 'package:m16_toolchain_pub/lab_16_01_pubspec_deps.dart';

void main() {
  final doc = {
    'environment': {'sdk': '^3.3.0'},
    'dependencies': {'http': '^1.2.0', 'path': '1.9.0'},
  };

  test('readSdkConstraint', () {
    expect(readSdkConstraint(doc), '^3.3.0');
  });

  test('readDeps', () {
    final deps = readDeps(doc);
    expect(deps.map((d) => d.name), containsAll(['http', 'path']));
  });
}
