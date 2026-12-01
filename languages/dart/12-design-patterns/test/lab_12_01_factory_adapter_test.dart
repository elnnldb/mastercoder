import 'package:test/test.dart';
import 'package:m12_design_patterns/lab_12_01_factory_adapter.dart';

void main() {
  test('adapter', () {
    final seen = <String>[];
    final l = FnLoggerAdapter(seen.add);
    l.log('x');
    expect(seen, ['x']);
  });

  test('factory', () {
    expect(createLogger('console'), isA<ConsoleLogger>());
    final seen = <String>[];
    createLogger('fn', fn: seen.add).log('y');
    expect(seen, ['y']);
  });
}
