"""Lab 02-01 — HMAC-SHA256 tag

WHY: Authenticity requires a key. HMAC is the stdlib workhorse.

WORKED EXAMPLE: RFC 4231 case truncated check via full digest compare.

HARD MODE: blank and rebuild in 48h.
"""
from __future__ import annotations

import hmac
import hashlib


def hmac_sha256(key: bytes, msg: bytes) -> bytes:
    return hmac.new(key, msg, hashlib.sha256).digest()
