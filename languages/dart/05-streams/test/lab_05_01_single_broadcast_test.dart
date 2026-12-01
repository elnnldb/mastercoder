import 'package:test/test.dart';
import 'package:m05_streams/lab_05_01_single_broadcast.dart';

void main() {
  test('countTo', () async {
    expect(await countTo(3).toList(), [1, 2, 3]);
  });

  test('asBroadcastCount allows two listeners', () async {
    final s = asBroadcastCount(2);
    final a = s.toList();
    final b = s.toList();
    expect(await a, [1, 2]);
    expect(await b, [1, 2]);
  });
}
