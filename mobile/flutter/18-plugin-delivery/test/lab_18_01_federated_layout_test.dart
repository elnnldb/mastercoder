import 'package:test/test.dart';
import 'package:m18_plugin_delivery/lab_18_01_federated_layout.dart';
void main() {
  test('18-01', () {
    expect(federatedPackages('battery'), [
      'battery', 'battery_platform_interface', 'battery_android', 'battery_ios', 'battery_web',
    ]);
  });
}
