/// Lab 11-03 — command undo
///
/// **WHY:** Editor/form undo without Command history becomes ad-hoc snapshots.
/// Execute/undo pairs + bus history keep UX reversible.
///
/// **WORKED EXAMPLE:** Append Hi + ! → `Hi!`; undo → `Hi`.
///
/// **HARD MODE:** Blank execute/undo/bus; restore buffer length blind.
abstract class Command {
  void execute();
  void undo();
}

class AppendCommand implements Command {
  AppendCommand(this.buf, this.chunk);
  final StringBuffer buf;
  final String chunk;
  @override
  void execute() => buf.write(chunk);
  @override
  void undo() {
    final s = buf.toString();
    buf
      ..clear()
      ..write(s.substring(0, s.length - chunk.length));
  }
}

class CommandBus {
  final List<Command> _history = [];
  void run(Command c) {
    c.execute();
    _history.add(c);
  }

  void undo() {
    if (_history.isEmpty) return;
    _history.removeLast().undo();
  }
}
