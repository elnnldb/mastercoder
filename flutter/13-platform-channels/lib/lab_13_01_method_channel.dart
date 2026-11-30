/// Lab 13-01 — MethodChannel
///
/// **WHY:** Unknown methods and non-codec types crash native bridges in prod.
/// Explicit handler maps + codec checks catch them in Dart tests.
///
/// **WORKED EXAMPLE:** invoke sum {a:2,b:3} → 5; missing → Exception;
/// int ok, DateTime not standard codec.
///
/// **HARD MODE:** Blank invoke/codec; enforce handler + types blind.
class MethodChannelStub {
  MethodChannelStub(this.handlers);
  final Map<String, Future<Object?> Function(Object?)> handlers;
  Future<Object?> invoke(String method, [Object? args]) async {
    final handler = handlers[method];
    if (handler == null) throw Exception('missing method: $method');
    return handler(args);
  }
}

bool isStandardCodecType(Object? value) {
  if (value == null || value is bool || value is num || value is String) return true;
  if (value is List || value is Map) return true;
  return false;
}
