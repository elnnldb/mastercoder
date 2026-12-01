import 'package:test/test.dart';
import 'package:m13_platform_channels/lab_13_02_event_channel.dart';
void main() {
  test('13-02', () async {
    final e = EventChannelStub();
    final sub = e.receiveBroadcastStream().listen((_) {});
    await Future<void>.delayed(Duration.zero);
    await sub.cancel();
    e.onCancel();
    expect(e.cancelled, isTrue);
  });
}
