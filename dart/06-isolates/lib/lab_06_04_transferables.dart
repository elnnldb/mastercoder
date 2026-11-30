/// Lab 06-04 — Transferables / shared awareness
///
/// **WHY:** Isolates never share mutable heap. Large buffers copied on every
/// message thrash GC. `TransferableTypedData` moves ownership of bytes; knowing
/// what is sendable prevents "Illegal argument in isolate message" in prod.
///
/// **WORKED EXAMPLE:** `roundTripTransferable([1,2,3])` → `[1,2,3]`;
/// `isLikelySendable(1)` / `'x'` / `Uint8List` → true; `Object()` → false.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

import 'dart:isolate';
import 'dart:typed_data';

/// Wrap [bytes] in TransferableTypedData and materialize back to Uint8List
/// (same isolate is fine for the contract drill).
Uint8List roundTripTransferable(Uint8List bytes) {
  final t = TransferableTypedData.fromList([bytes]);
  // materialize() transfers ownership; further materialize would throw.
  return t.materialize().asUint8List();
}

/// True if [message] is sendable to another isolate (primitives, typed data, lists thereof).
bool isLikelySendable(Object? message) {
  if (message == null) return true;
  if (message is num || message is String || message is bool) return true;
  if (message is TypedData) return true;
  if (message is TransferableTypedData) return true;
  if (message is List) {
    return message.every(isLikelySendable);
  }
  if (message is Map) {
    return message.keys.every(isLikelySendable) &&
        message.values.every(isLikelySendable);
  }
  // Closures, arbitrary objects, ReceivePorts (wrong direction) → not sendable.
  return false;
}
