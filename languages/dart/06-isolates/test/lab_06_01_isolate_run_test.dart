import 'package:test/test.dart';
import 'package:m06_isolates/lab_06_01_isolate_run.dart';

void main() {
  test('sumInIsolate', () async {
    expect(await sumInIsolate(100), sumLocal(100));
  });
}
