import 'package:test/test.dart';
import 'package:m09_codegen/lab_09_01_annotations.dart';

void main() {
  test('annotationFor', () {
    expect((annotationFor('User.id') as JsonKey).name, 'user_id');
    expect(annotationFor('missing'), isNull);
  });

  test('hasTodo', () {
    expect(hasTodo('Worker.run'), isTrue);
    expect(hasTodo('User.id'), isFalse);
  });
}
