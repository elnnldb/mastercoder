import 'package:test/test.dart';
import 'package:m16_build_toolchain/lab_16_02_targets.dart';
void main() {
  test('16-02', () {
    expect(ciMatrix(desktop: false, web: false), {'android', 'ios'});
    expect(ciMatrix(desktop: true, web: true), {'android', 'ios', 'macos', 'windows', 'linux', 'web'});
  });
}
