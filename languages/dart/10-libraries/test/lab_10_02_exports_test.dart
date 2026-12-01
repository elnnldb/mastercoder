import 'package:test/test.dart';
import 'package:m10_libraries/lab_10_02_exports.dart';

void main() {
  test('exports alpha and betaPublic', () {
    expect(alpha(), 'alpha');
    expect(betaPublic(), 'beta');
  });

  test('barrelSmoke combines', () {
    expect(barrelSmoke(), 'alphabeta');
  });
}
