import 'package:test/test.dart';
import 'package:m15_production_issues/lab_15_01_cancel_no_leaks.dart';

void main() {
  test('cleanup on cancel', () async {
    final job = Job();
    var cancelled = false;
    final f = job.run(isCancelled: () => cancelled);
    cancelled = true;
    try {
      await f;
    } catch (_) {}
    expect(job.cleaned, isTrue);
  });

  test('success path cleans', () async {
    final job = Job();
    await job.run(isCancelled: () => false);
    expect(job.cleaned, isTrue);
    expect(job.started, isTrue);
  });
}
