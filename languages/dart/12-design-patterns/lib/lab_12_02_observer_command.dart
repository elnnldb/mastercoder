/// Lab 12-02 — Observer + command
///
/// **WHY:** Observer fans out events to N listeners without the publisher
/// knowing who cares. Command reifies an operation (`execute`) so you can
/// queue, undo, or log intents — not just call methods inline.
///
/// **WORKED EXAMPLE:** subscribe then `publish('ping')` → listener sees
/// `'ping'`; `AppendCommand(buf,'a').execute()` then `'b'` → `buf == 'ab'`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

typedef Listener = void Function(String event);

class EventBus {
  final _listeners = <Listener>[];
  void subscribe(Listener l) => _listeners.add(l);
  void publish(String event) {
    // Snapshot-safe: iterate a copy if listeners mutate during notify.
    for (final l in List<Listener>.of(_listeners)) {
      l(event);
    }
  }
}

abstract class Command {
  void execute();
}

class AppendCommand implements Command {
  AppendCommand(this.buf, this.text);
  final StringBuffer buf;
  final String text;
  @override
  void execute() => buf.write(text);
}
