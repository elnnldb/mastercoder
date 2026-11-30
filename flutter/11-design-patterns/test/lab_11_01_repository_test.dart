import 'package:test/test.dart';
import 'package:m11_design_patterns/lab_11_01_repository.dart';
void main() {
  test('11-01', () async {
    final r = InMemoryNotesRepo();
    await r.add('a');
    expect(await r.list(), ['a']);
  });
}
