"""Lab 05-02 — teaching HMAC-then-XOR seal

*** NOT FOR PRODUCTION ***
This is a framed teaching demo: XOR with keystream from HMAC counter + HMAC tag.
It exists to show AEAD *shape* (nonce, aad, ciphertext, tag) using only stdlib.
Use the `cryptography` package (AES-GCM / ChaCha20-Poly1305) or Fernet in real systems.

WHY: Engineers must recognize the AEAD contract before picking a library.

HARD MODE: blank and rebuild in 48h.
"""
from __future__ import annotations

import hashlib
import hmac
import os
import struct


class TeachingHmacXorAEAD:
    """NOT FOR PROD — teaching only."""

    def __init__(self, key: bytes):
        if len(key) < 32:
            raise ValueError("key must be >= 32 bytes")
        self._key = key

    def _keystream(self, nonce: bytes, length: int) -> bytes:
        out = bytearray()
        counter = 0
        while len(out) < length:
            block = hmac.new(self._key, nonce + struct.pack(">I", counter), hashlib.sha256).digest()
            out.extend(block)
            counter += 1
        return bytes(out[:length])

    def seal(self, plaintext: bytes, *, aad: bytes = b"", nonce: bytes | None = None) -> bytes:
        if nonce is None:
            nonce = os.urandom(16)
        if len(nonce) != 16:
            raise ValueError("nonce must be 16 bytes")
        ks = self._keystream(nonce, len(plaintext))
        ct = bytes(p ^ k for p, k in zip(plaintext, ks))
        tag = hmac.new(self._key, b"TAG" + aad + nonce + ct, hashlib.sha256).digest()
        return nonce + ct + tag

    def open(self, blob: bytes, *, aad: bytes = b"") -> bytes:
        if len(blob) < 16 + 32:
            raise ValueError("ciphertext too short")
        nonce, rest = blob[:16], blob[16:]
        ct, tag = rest[:-32], rest[-32:]
        expected = hmac.new(self._key, b"TAG" + aad + nonce + ct, hashlib.sha256).digest()
        if not hmac.compare_digest(expected, tag):
            raise ValueError("authentication failed")
        ks = self._keystream(nonce, len(ct))
        return bytes(c ^ k for c, k in zip(ct, ks))


def fernet_note() -> str:
    return (
        "Production: pip install cryptography; "
        "from cryptography.fernet import Fernet; "
        "or AESGCM from cryptography.hazmat.primitives.ciphers.aead"
    )
