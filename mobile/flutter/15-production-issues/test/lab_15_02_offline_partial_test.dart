import 'package:flutter_test/flutter_test.dart';
import 'package:m15_production_issues/lab_15_02_offline_partial.dart';
void main() {
  test('15-02', () async {
    final results = await BatchSync().syncAll([
      () async {},
      () async => throw Exception('nope'),
      () async {},
    ]);
    expect(results, [ItemResult.ok, ItemResult.fail, ItemResult.ok]);
  });
}
