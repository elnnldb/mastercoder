import 'package:test/test.dart';
import 'package:m19_platform_deep/lab_19_02_desktop_windowing.dart';
void main() {
  test('19-02', () {
    final w = WindowState();
    w.resize(1024, 768);
    expect(w.width, 1024);
    expect(w.requestClose(dirty: true), isFalse);
    expect(w.requestClose(dirty: false), isTrue);
  });
}
