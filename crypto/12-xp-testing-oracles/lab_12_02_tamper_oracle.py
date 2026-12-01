"""Lab 12-02 — tamper reject oracle

WHY: Authentication must fail closed on bit flips.

WORKED EXAMPLE: flip each region; open must raise.

HARD MODE: blank and rebuild in 48h.
"""
from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "05-symmetric-aead-sketch"))

from lab_05_02_teaching_hmac_xor import TeachingHmacXorAEAD  # noqa: E402


def tamper_is_rejected(msg: bytes = b"payload") -> bool:
    box = TeachingHmacXorAEAD(b"p" * 32)
    blob = bytearray(box.seal(msg, aad=b"a"))
    # flip a ciphertext byte (after nonce)
    blob[20] ^= 0xFF
    try:
        box.open(bytes(blob), aad=b"a")
        return False
    except ValueError:
        return True
