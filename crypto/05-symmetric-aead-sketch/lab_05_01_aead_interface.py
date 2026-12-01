"""Lab 05-01 — AEAD interface

WHY: Application code should depend on seal/open — not a specific cipher.
Swap teaching backend vs PyCA Fernet later without rewriting callers.

WORKED EXAMPLE: Protocol with seal/open + associated data.

HARD MODE: blank and rebuild in 48h.
"""
from __future__ import annotations

from typing import Protocol


class AEAD(Protocol):
    def seal(self, plaintext: bytes, *, aad: bytes = b"", nonce: bytes | None = None) -> bytes: ...
    def open(self, blob: bytes, *, aad: bytes = b"") -> bytes: ...


def roundtrip(box: AEAD, msg: bytes, aad: bytes = b"") -> bytes:
    return box.open(box.seal(msg, aad=aad), aad=aad)
