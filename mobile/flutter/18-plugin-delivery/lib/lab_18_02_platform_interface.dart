/// Lab 18-02 — platform interface
///
/// **WHY:** App code must not bind to MethodChannel strings directly — breaks
/// federated swaps. Platform interface + invoke('level') keeps the contract.
///
/// **WORKED EXAMPLE:** invoke returns 77 → level() == 77.
///
/// **HARD MODE:** Blank level(); call method name exactly blind.
abstract class BatteryPlatform {
  Future<int> level();
}

class MethodChannelBattery extends BatteryPlatform {
  MethodChannelBattery(this.invoke);
  final Future<Object?> Function(String method) invoke;
  @override
  Future<int> level() async {
    final result = await invoke('level');
    return result as int;
  }
}
