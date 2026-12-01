import 'package:test/test.dart';
import 'package:m10_solid_clean/lab_10_02_feature_modules.dart';
void main() {
  test('10-02', () {
    expect(allowedImport(fromLayer: 'ui', toLayer: 'domain'), isTrue);
    expect(allowedImport(fromLayer: 'data', toLayer: 'domain'), isTrue);
    expect(allowedImport(fromLayer: 'domain', toLayer: 'ui'), isFalse);
    expect(allowedImport(fromLayer: 'domain', toLayer: 'data'), isFalse);
    expect(allowedImport(fromLayer: 'ui', toLayer: 'data'), isFalse);
  });
}
