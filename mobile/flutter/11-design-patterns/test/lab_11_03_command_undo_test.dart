import 'package:test/test.dart';
import 'package:m11_design_patterns/lab_11_03_command_undo.dart';
void main() {
  test('11-03', () {
    final buf = StringBuffer();
    final bus = CommandBus();
    bus.run(AppendCommand(buf, 'Hi'));
    bus.run(AppendCommand(buf, '!'));
    expect(buf.toString(), 'Hi!');
    bus.undo();
    expect(buf.toString(), 'Hi');
  });
}
