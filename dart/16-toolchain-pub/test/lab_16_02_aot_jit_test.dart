import 'dart:io';
import 'package:test/test.dart';

void main() {
  test('lab_16_02_aot_jit written answers', () {
    final f = File('lib/lab_16_02_aot_jit.md');
    expect(f.existsSync(), isTrue, reason: 'Expected lib/lab_16_02_aot_jit.md');
    final body = f.readAsStringSync();
    expect(body.contains('## Answers'), isTrue,
        reason: 'Add a ## Answers section and write your responses');
    final after = body.split('## Answers').skip(1).join('## Answers').trim();
    expect(after.length, greaterThan(40),
        reason: '## Answers must contain your written responses');
  });
}
