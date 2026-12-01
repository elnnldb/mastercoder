import 'package:test/test.dart';
import 'package:m13_platform_channels/lab_13_01_method_channel.dart';
void main() {
  test('13-01', () async {
    final ch = MethodChannelStub({
      'sum': (args) async {
        final m = args as Map;
        return (m['a'] as int) + (m['b'] as int);
      },
    });
    expect(await ch.invoke('sum', {'a': 2, 'b': 3}), 5);
    expect(ch.invoke('missing'), throwsA(isA<Exception>()));
    expect(isStandardCodecType(1), isTrue);
    expect(isStandardCodecType(DateTime.now()), isFalse);
  });
}
