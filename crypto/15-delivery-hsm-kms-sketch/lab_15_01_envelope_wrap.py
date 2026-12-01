"""Lab 15-01 — envelope encryption wrap

WHY: KMS/HSM holds KEK; data encrypted with ephemeral DEK; DEK wrapped by KEK.
Apps never persist raw DEKs next to ciphertext without wrap.

WORKED EXAMPLE: fake KMS wrap/unwrap using HMAC-masked teaching seal.

HARD MODE: blank and rebuild in 48h.

NOTE: Teaching wrap only — use cloud KMS / HSM APIs in production.
"""
from __future__ import annotations

import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "05-symmetric-aead-sketch"))

from lab_05_02_teaching_hmac_xor import TeachingHmacXorAEAD  # noqa: E402


class FakeKMS:
    """NOT FOR PROD — local stand-in for KEK operations."""

    def __init__(self, kek: bytes):
        self._box = TeachingHmacXorAEAD(kek)

    def wrap_dek(self, dek: bytes) -> bytes:
        return self._box.seal(dek, aad=b"dek-wrap")

    def unwrap_dek(self, wrapped: bytes) -> bytes:
        return self._box.open(wrapped, aad=b"dek-wrap")


def envelope_seal(kms: FakeKMS, plaintext: bytes) -> tuple[bytes, bytes]:
    dek = os.urandom(32)
    data_box = TeachingHmacXorAEAD(dek)
    ct = data_box.seal(plaintext, aad=b"data")
    wrapped = kms.wrap_dek(dek)
    return wrapped, ct
