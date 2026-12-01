"""Lab 05-01 — Bounded buffer copy

**WHY:** Memory-safe patterns refuse oversize copies.
**WORKED EXAMPLE:** copy at most capacity bytes.
**HARD MODE:** Rebuild without silent truncation surprises — return written count.
"""
from __future__ import annotations

class BoundsError(ValueError):
    pass

def bounded_copy(dst: bytearray, src: bytes, *, max_len: int | None = None) -> int:
    limit = len(dst) if max_len is None else min(len(dst), max_len)
    if len(src) > limit:
        raise BoundsError(f"src length {len(src)} exceeds bound {limit}")
    dst[: len(src)] = src
    return len(src)

def safe_slice(buf: bytes, offset: int, length: int) -> bytes:
    if offset < 0 or length < 0 or offset + length > len(buf):
        raise BoundsError("slice out of bounds")
    return buf[offset : offset + length]
