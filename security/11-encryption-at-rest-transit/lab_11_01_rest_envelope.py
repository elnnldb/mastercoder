"""Lab 11-01 — At-rest envelope seal sketch

**WHY:** Encrypt data with DEK; wrap DEK with KEK (envelope).
**WORKED EXAMPLE:** seal → (wrapped_dek, ciphertext); open reverses.
**HARD MODE:** Rebuild envelope; teaching XOR labeled NOT FOR PROD.
NOT FOR PRODUCTION — teaching sketch only.
"""
from __future__ import annotations
import os
from dataclasses import dataclass

def _xor(data: bytes, key: bytes) -> bytes:
    return bytes(d ^ key[i % len(key)] for i, d in enumerate(data))

@dataclass(frozen=True)
class Envelope:
    wrapped_dek: bytes
    ciphertext: bytes

def seal(plaintext: bytes, kek: bytes) -> Envelope:
    dek = os.urandom(16)
    return Envelope(_xor(dek, kek), _xor(plaintext, dek))

def open_envelope(env: Envelope, kek: bytes) -> bytes:
    dek = _xor(env.wrapped_dek, kek)
    return _xor(env.ciphertext, dek)
