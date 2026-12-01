"""Lab 02-02 — compare_digest gate

WHY: `==` on digests can leak timing. Always verify MACs with hmac.compare_digest.

WORKED EXAMPLE: accept only when tag matches; reject wrong length safely.

HARD MODE: blank and rebuild in 48h.
"""
from __future__ import annotations

import hmac
import hashlib


def verify_hmac(key: bytes, msg: bytes, tag: bytes) -> bool:
    expected = hmac.new(key, msg, hashlib.sha256).digest()
    if len(tag) != len(expected):
        return False
    return hmac.compare_digest(expected, tag)
