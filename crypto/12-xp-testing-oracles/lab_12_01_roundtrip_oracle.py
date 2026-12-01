"""Lab 12-01 — decrypt∘encrypt property

WHY: Crypto bugs hide in edge cases. Property tests: open(seal(m)) == m.

WORKED EXAMPLE: oracle over teaching AEAD.

HARD MODE: blank and rebuild in 48h.
"""
from __future__ import annotations

import sys
from pathlib import Path

# Allow importing teaching AEAD from sibling module path when run alone
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "05-symmetric-aead-sketch"))

from lab_05_02_teaching_hmac_xor import TeachingHmacXorAEAD  # noqa: E402


def roundtrip_property(msg: bytes, aad: bytes = b"") -> bool:
    box = TeachingHmacXorAEAD(b"p" * 32)
    return box.open(box.seal(msg, aad=aad), aad=aad) == msg
