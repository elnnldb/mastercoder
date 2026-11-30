import 'package:test/test.dart';
import 'package:m05_streams/lab_05_04_cancel_pause.dart';

void main() {
  test('TrackedStream counts cancels', () async {
    final t = TrackedStream();
    final sub = t.ticks(5).listen((_) {});
    await sub.cancel();
    expect(t.cancelCount, 1);
  });

  test('pauseResume still gets all', () async {
    final r = await pauseResume(Stream.fromIterable([1, 2, 3]), 5);
    expect(r, [1, 2, 3]);
  });
}
