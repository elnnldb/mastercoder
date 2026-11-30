import 'dart:typed_data';
import 'package:test/test.dart';
import 'package:m06_isolates/lab_06_04_transferables.dart';

void main() {
  test('roundTripTransferable', () {
    final src = Uint8List.fromList([1, 2, 3]);
    expect(roundTripTransferable(src), [1, 2, 3]);
  });

  test('isLikelySendable', () {
    expect(isLikelySendable(1), isTrue);
    expect(isLikelySendable('x'), isTrue);
    expect(isLikelySendable(Uint8List(2)), isTrue);
    expect(isLikelySendable(Object()), isFalse);
  });
}
