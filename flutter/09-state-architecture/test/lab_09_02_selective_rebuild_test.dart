import 'package:test/test.dart';
import 'package:m09_state_architecture/lab_09_02_selective_rebuild.dart';
void main() {
  test('09-02', () {
    expect(whoRebuilds(listenersBySlice: {'user': {'header'}, 'cart': {'badge', 'cartPage'}}, changedSlice: 'cart'), {'badge', 'cartPage'});
  });
}
