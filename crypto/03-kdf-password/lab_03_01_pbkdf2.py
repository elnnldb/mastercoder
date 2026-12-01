"""Lab 03-01 — PBKDF2 derive

WHY: Password verifiers need salt + iteration count. PBKDF2 is in hashlib.

WORKED EXAMPLE: derive 32-byte key; wrong password differs.

HARD MODE: blank and rebuild in 48h.
"""
from __future__ import annotations

import hashlib
import hmac


def pbkdf2_sha256(password: str, salt: bytes, iterations: int = 100_000, dklen: int = 32) -> bytes:
    return hashlib.pbkdf2_hmac("sha256", password.encode("utf-8"), salt, iterations, dklen=dklen)


def verify_password(password: str, salt: bytes, expected: bytes, iterations: int = 100_000) -> bool:
    got = pbkdf2_sha256(password, salt, iterations=iterations, dklen=len(expected))
    return hmac.compare_digest(got, expected)
