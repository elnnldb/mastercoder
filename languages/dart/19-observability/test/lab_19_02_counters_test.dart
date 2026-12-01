import 'package:test/test.dart';
import 'package:m19_observability/lab_19_02_counters.dart';

void main() {
  test('increments with label order independence', () {
    final c = CounterRegistry();
    c.inc('http_requests', {'route': '/a', 'code': '200'});
    c.inc('http_requests', {'code': '200', 'route': '/a'}, 2);
    c.inc('http_requests', {'route': '/a', 'code': '500'});
    expect(c.get('http_requests', {'route': '/a', 'code': '200'}), 3);
    expect(c.get('http_requests', {'route': '/a', 'code': '500'}), 1);
    expect(c.get('http_requests', {'route': '/missing', 'code': '200'}), 0);
  });

  test('snapshot', () {
    final c = CounterRegistry();
    c.inc('x');
    expect(c.snapshot()['x|'], 1);
  });
}
