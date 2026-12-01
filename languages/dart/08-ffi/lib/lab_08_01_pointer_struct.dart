/// Lab 08-01 — Pointer / Struct sketch
///
/// **WHY:** FFI bugs are silent memory corruption. Before linking a `.so`, you
/// must own layout (endianness, field offsets) and pointer arithmetic. Packing
/// structs with `ByteData` drills the same discipline real `Struct` subclasses use.
///
/// **WORKED EXAMPLE:** `PointStruct(1.5, -2.0)` round-trips via 16 LE float64 bytes;
/// `offset(FakePointer(100), 16).address` → `116`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO
// Sketch only — no real .so required. Model pointer/struct layout in Dart.

import 'dart:typed_data';

class FakePointer<T> {
  final int address;
  const FakePointer(this.address);
  FakePointer<R> cast<R>() => FakePointer<R>(address);
}

class PointStruct {
  final double x;
  final double y;
  const PointStruct(this.x, this.y);

  /// Pack as little-endian float64 pair into 16 bytes (list of ints 0-255).
  List<int> toBytes() {
    final bd = ByteData(16);
    bd.setFloat64(0, x, Endian.little);
    bd.setFloat64(8, y, Endian.little);
    return bd.buffer.asUint8List().toList();
  }

  static PointStruct fromBytes(List<int> bytes) {
    final bd = ByteData.sublistView(Uint8List.fromList(bytes));
    return PointStruct(
      bd.getFloat64(0, Endian.little),
      bd.getFloat64(8, Endian.little),
    );
  }
}

FakePointer<PointStruct> offset(FakePointer<PointStruct> p, int bytes) {
  // Pointer arithmetic is in bytes, not elements — match C `char*`-style offsets.
  return FakePointer<PointStruct>(p.address + bytes);
}
