import 'dart:isolate';
import 'package:test/test.dart';
import 'package:m06_isolates/lab_06_02_ports.dart';

void main() {
  test('echo isolate', () async {
    final (send, replies) = await spawnEcho();
    send.send('ping');
    expect(await replies.first, 'ping');
    send.send('stop');
  });
}
