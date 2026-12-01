import 'package:test/test.dart';
import 'package:m10_solid_clean/lab_10_01_ports_adapters.dart';
void main() {
  test('10-01', () async {
    expect(await Greeter(MemoryUserAdapter({'1': 'Ada'})).greet('1'), 'Hello Ada');
  });
}
