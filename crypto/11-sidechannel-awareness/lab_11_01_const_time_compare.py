"""Lab 11-01 — constant-time compare

WHY: Early-exit byte compares leak secrets via timing. Use hmac.compare_digest.

WORKED EXAMPLE: wrap compare_digest; reject length mismatch without leaking body.

HARD MODE: blank and rebuild in 48h.
"""
from __future__ import annotations

import hmac


def const_time_eq(a: bytes, b: bytes) -> bool:
    if len(a) != len(b):
        return False
    return hmac.compare_digest(a, b)
