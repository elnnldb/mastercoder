import 'package:test/test.dart';
import 'package:m11_architecture_solid/lab_11_02_ocp_strategy.dart';

void main() {
  test('flat', () {
    expect(Cart(FlatRate(100)).total(3), 300);
  });

  test('bulk: 10% off when units >= 10 else flat 100', () {
    final c = Cart(BulkDiscount());
    expect(c.total(5), 500);
    expect(c.total(10), 900);
  });
}
