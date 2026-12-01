"""Lab 01-01 — SHA-256 digest

WHY: Content-addressing and integrity checks start with collision-resistant hashes.
Hashes are not MACs — anyone can recompute them.

WORKED EXAMPLE: sha256(b"abc") known test vector.

HARD MODE: blank and rebuild in 48h.
"""
from __future__ import annotations

import hashlib


def sha256_hex(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def digests_equal(a: bytes, b: bytes) -> bool:
    """Integrity check: compare digests of two payloads."""
    return sha256_hex(a) == sha256_hex(b)
