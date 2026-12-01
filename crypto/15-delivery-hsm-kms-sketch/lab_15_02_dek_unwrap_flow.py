"""Lab 15-02 — DEK unwrap flow

WHY: Open path: unwrap DEK via KMS → open data. Fail closed if wrap invalid.

WORKED EXAMPLE: envelope_open helper.

HARD MODE: blank and rebuild in 48h.
"""
from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "05-symmetric-aead-sketch"))

from lab_05_02_teaching_hmac_xor import TeachingHmacXorAEAD  # noqa: E402
from lab_15_01_envelope_wrap import FakeKMS  # noqa: E402


def envelope_open(kms: FakeKMS, wrapped_dek: bytes, ct: bytes) -> bytes:
    dek = kms.unwrap_dek(wrapped_dek)
    return TeachingHmacXorAEAD(dek).open(ct, aad=b"data")
