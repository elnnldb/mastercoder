"""Lab 03-02 — scrypt derive

WHY: scrypt adds memory hardness vs PBKDF2. Still via hashlib on modern Python.

WORKED EXAMPLE: small N for tests; document production params separately.

HARD MODE: blank and rebuild in 48h.

NOTE: Test params are intentionally small — NOT production parameters.
"""
from __future__ import annotations

import hashlib
import hmac


def scrypt_derive(password: str, salt: bytes, *, n: int = 2**14, r: int = 8, p: int = 1, dklen: int = 32) -> bytes:
    return hashlib.scrypt(password.encode("utf-8"), salt=salt, n=n, r=r, p=p, dklen=dklen)


def verify_scrypt(password: str, salt: bytes, expected: bytes, **kwargs) -> bool:
    got = scrypt_derive(password, salt, dklen=len(expected), **kwargs)
    return hmac.compare_digest(got, expected)
