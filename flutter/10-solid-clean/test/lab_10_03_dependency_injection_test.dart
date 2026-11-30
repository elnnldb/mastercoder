import 'package:test/test.dart';
import 'package:m10_solid_clean/lab_10_03_dependency_injection.dart';
void main() {
  test('10-03', () {
    final l = Locator();
    l.register<String>('api');
    expect(l.get<String>(), 'api');
    expect(compositionRootName(), 'main');
  });
}
