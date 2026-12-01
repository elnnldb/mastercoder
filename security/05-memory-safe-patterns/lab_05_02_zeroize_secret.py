"""Lab 05-02 — Zeroize secret buffer

**WHY:** Clear secrets from mutable buffers after use.
**WORKED EXAMPLE:** wipe(bytearray) → all zeros.
**HARD MODE:** Rebuild wipe; refuse to leave residual bytes.
"""
from __future__ import annotations

def zeroize(buf: bytearray) -> None:
    for i in range(len(buf)):
        buf[i] = 0

def with_secret(raw: bytes, fn):
    buf = bytearray(raw)
    try:
        return fn(bytes(buf))
    finally:
        zeroize(buf)
