import 'package:test/test.dart';
import 'package:m11_architecture_solid/lab_11_01_srp_dip.dart';

void main() {
  test('greet known', () async {
    final g = Greeter(InMemoryUserRepository({'1': 'Ada'}));
    expect(await g.greet('1'), 'Hello, Ada');
  });

  test('greet unknown', () async {
    final g = Greeter(InMemoryUserRepository({}));
    expect(await g.greet('x'), 'Hello, stranger');
  });
}
