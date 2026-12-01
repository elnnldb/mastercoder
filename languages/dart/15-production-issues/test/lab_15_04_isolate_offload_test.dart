import 'package:test/test.dart';
import 'package:m15_production_issues/lab_15_04_isolate_offload.dart';

void main() {
  test('small stays local-correct', () async {
    expect(await sumMaybeIsolate(10, threshold: 100), sumLocal(10));
  });

  test('large offload-correct', () async {
    expect(await sumMaybeIsolate(1000, threshold: 100), sumLocal(1000));
  });
}
