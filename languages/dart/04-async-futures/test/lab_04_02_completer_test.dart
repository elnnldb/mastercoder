import 'package:test/test.dart';
import 'package:m04_async_futures/lab_04_02_completer.dart';

void main() {
  test('fromCallback', () async {
    final f = fromCallback((cb) {
      Future.microtask(() => cb('ok'));
    });
    expect(await f, 'ok');
  });

  test('failAfter', () async {
    expect(
      () => failAfter(1, StateError('x')),
      throwsA(isA<StateError>()),
    );
  });
}
