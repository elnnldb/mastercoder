/// Lab 06-02 — SendPort / ReceivePort
///
/// **WHY:** Long-lived workers need a message protocol, not N× `Isolate.run`.
/// Ports are the channel: main keeps a SendPort; worker echoes until `'stop'`.
/// Leaking ReceivePorts keeps isolates alive after you think they died.
///
/// **WORKED EXAMPLE:** send `'ping'` → reply `'ping'`; send `'stop'` to shut down.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

import 'dart:async';
import 'dart:isolate';

/// Spawn isolate that echoes messages until it receives `'stop'`.
/// Returns a send port to talk to the worker and a stream of replies.
Future<(SendPort send, Stream<Object?> replies)> spawnEcho() async {
  final mainReceive = ReceivePort();
  // Buffer replies so the test can listen after the handshake without dropping.
  final controller = StreamController<Object?>();
  final handshake = Completer<SendPort>();

  mainReceive.listen((msg) {
    if (!handshake.isCompleted && msg is SendPort) {
      handshake.complete(msg);
      return; // don't surface the handshake port as a reply
    }
    if (!controller.isClosed) controller.add(msg);
  });

  await Isolate.spawn(_echoEntry, mainReceive.sendPort);
  final workerSend = await handshake.future;
  return (workerSend, controller.stream);
}

void _echoEntry(SendPort toMain) {
  final inbox = ReceivePort();
  toMain.send(inbox.sendPort);
  inbox.listen((msg) {
    if (msg == 'stop') {
      inbox.close();
      return;
    }
    toMain.send(msg);
  });
}
