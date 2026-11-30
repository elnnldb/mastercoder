import 'dart:io';
import 'package:test/test.dart';

void main() {
  test('lab_09_02_codegen_sketch written answers', () {
    final f = File('lib/lab_09_02_codegen_sketch.md');
    expect(f.existsSync(), isTrue, reason: 'Expected lib/lab_09_02_codegen_sketch.md');
    final body = f.readAsStringSync();
    expect(body.contains('## Answers'), isTrue,
        reason: 'Add a ## Answers section and write your responses');
    final after = body.split('## Answers').skip(1).join('## Answers').trim();
    expect(after.length, greaterThan(40),
        reason: '## Answers must contain your written responses');
  });
}
