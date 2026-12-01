"""Lab 03-01 — Timing-safe password verify

**WHY:** Use compare_digest; store salted hashes, never plaintext.
**WORKED EXAMPLE:** verify(stored, candidate) True only on match.
**HARD MODE:** Rebuild verify without == on secrets.
"""
from __future__ import annotations
import hashlib
import hmac
import os

def hash_password(password: str, *, salt: bytes | None = None) -> tuple[bytes, bytes]:
    salt = salt if salt is not None else os.urandom(16)
    digest = hashlib.pbkdf2_hmac("sha256", password.encode(), salt, 100_000)
    return salt, digest

def verify_password(password: str, salt: bytes, expected: bytes) -> bool:
    digest = hashlib.pbkdf2_hmac("sha256", password.encode(), salt, 100_000)
    return hmac.compare_digest(digest, expected)
