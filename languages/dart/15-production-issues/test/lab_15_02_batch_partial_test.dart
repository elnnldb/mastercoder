import 'package:test/test.dart';
import 'package:m15_production_issues/lab_15_02_batch_partial.dart';

void main() {
  test('settleAll partial', () async {
    final r = await settleAll<int, int>([1, 2, 3], (x) async {
      if (x == 2) throw StateError('boom');
      return x * 10;
    });
    expect(r[0], isA<ItemOk<int>>());
    expect(r[1], isA<ItemFail<int>>());
    expect((r[2] as ItemOk<int>).value, 30);
  });
}
