"""Lab 14-01 — domain separation

WHY: Same key used in two protocols can enable cross-protocol attacks.
Prefix labels into MAC/KDF inputs.

WORKED EXAMPLE: mac(key, label || msg) differs across labels.

HARD MODE: blank and rebuild in 48h.
"""
from __future__ import annotations

import hashlib
import hmac


def domain_mac(key: bytes, domain: str, msg: bytes) -> bytes:
    return hmac.new(key, domain.encode("utf-8") + b"\0" + msg, hashlib.sha256).digest()
