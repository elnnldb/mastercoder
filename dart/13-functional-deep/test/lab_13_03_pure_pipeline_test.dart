import 'package:test/test.dart';
import 'package:m13_functional_deep/lab_13_03_pure_pipeline.dart';

void main() {
  test('normalizeEmail', () {
    expect(normalizeEmail('  Ada@X.COM '), 'ada@x.com');
    expect(normalizeEmail('nope'), isNull);
  });

  test('normalizeAll', () {
    expect(normalizeAll(['A@B.c', 'x', ' Y@Z.w ']), ['a@b.c', 'y@z.w']);
  });
}
