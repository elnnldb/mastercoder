import 'package:test/test.dart';
import 'package:m10_libraries/lab_10_01_privacy.dart';

void main() {
  test('publicGreeting', () {
    expect(publicGreeting('Ada'), '<<Ada');
  });

  test('debugSecret', () {
    expect(debugSecret(), '<<');
  });
}
