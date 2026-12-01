"""Lab 05-02 — Signed manifest check (educational)

**WHY:** OTA without authenticity is remote code execution. Check a signature sketch before apply.

**WORKED EXAMPLE:** hmac-like tag must match shared secret digest.

**HARD MODE:** Wipe; note real systems use asymmetric sigs; never invent crypto.
"""
from __future__ import annotations

import hashlib
import hmac


def manifest_tag(body: bytes, secret: bytes) -> str:
    return hmac.new(secret, body, hashlib.sha256).hexdigest()


def verify_manifest(body: bytes, secret: bytes, tag: str) -> bool:
    expected = manifest_tag(body, secret)
    return hmac.compare_digest(expected, tag)
