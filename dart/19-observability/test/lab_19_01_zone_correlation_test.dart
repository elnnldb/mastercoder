import 'package:test/test.dart';
import 'package:m19_observability/lab_19_01_zone_correlation.dart';

void main() {
  test('binds and restores', () {
    expect(currentCorrelationId(), isNull);
    final v = withCorrelation('req-1', () => currentCorrelationId());
    expect(v, 'req-1');
    expect(currentCorrelationId(), isNull);
  });

  test('nests', () {
    withCorrelation('outer', () {
      expect(currentCorrelationId(), 'outer');
      withCorrelation('inner', () {
        expect(currentCorrelationId(), 'inner');
      });
      expect(currentCorrelationId(), 'outer');
    });
  });

  test('async bind', () async {
    final id = await withCorrelationAsync('async-1', () async {
      await Future<void>.value();
      return currentCorrelationId();
    });
    expect(id, 'async-1');
    expect(currentCorrelationId(), isNull);
  });
}
