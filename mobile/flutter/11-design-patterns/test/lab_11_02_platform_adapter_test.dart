import 'package:test/test.dart';
import 'package:m11_design_patterns/lab_11_02_platform_adapter.dart';
void main() {
  test('11-02', () {
    expect(selectAdapter('io'), isA<IoPathAdapter>());
    expect(selectAdapter('web'), isA<WebPathAdapter>());
    expect(IoPathAdapter().tempDir(), '/tmp');
    expect(WebPathAdapter().tempDir(), '/web_tmp');
  });
}
