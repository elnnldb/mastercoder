/// Lab 13-02 — EventChannel
///
/// **WHY:** Event streams that ignore cancel keep native sensors hot after
/// route pop — battery + crash reports. Mirror cancel into a flag.
///
/// **WORKED EXAMPLE:** listen → cancel → onCancel → cancelled true.
///
/// **HARD MODE:** Blank stream/onCancel; wire cancel flag blind.
class EventChannelStub {
  bool cancelled = false;
  Stream<int> receiveBroadcastStream() async* {
    yield 0;
  }

  void onCancel() {
    cancelled = true;
  }
}
