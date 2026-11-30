import 'package:test/test.dart';
import 'package:m05_streams/lab_05_02_transform.dart';

void main() {
  test('doubleAsync', () async {
    expect(await doubleAsync(Stream.fromIterable([1, 2])).toList(), [2, 4]);
  });

  test('labelInts', () async {
    expect(await labelInts(Stream.fromIterable([3])).toList(), ['n=3']);
  });
}
