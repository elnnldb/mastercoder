import 'package:test/test.dart';
import 'package:m18_plugin_delivery/lab_18_02_platform_interface.dart';
void main() {
  test('18-02', () async {
    final b = MethodChannelBattery((m) async {
      expect(m, 'level');
      return 77;
    });
    expect(await b.level(), 77);
  });
}
