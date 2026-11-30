import 'package:test/test.dart';
import 'package:m19_platform_deep/lab_19_03_mobile_lifecycle.dart';
void main() {
  test('19-03', () {
    expect(onLifecycle(AppLifecycle.resumed, uploadInFlight: true), 'continue');
    expect(onLifecycle(AppLifecycle.paused, uploadInFlight: true), 'checkpoint');
    expect(onLifecycle(AppLifecycle.detached, uploadInFlight: false), 'cancel_ui');
    expect(onLifecycle(AppLifecycle.hidden, uploadInFlight: false), 'ignore');
  });
}
