"""Lab 10-02 — revoke + dual verify helper

WHY: After grace period, drop previous. Verification tries keys until one works.

WORKED EXAMPLE: HMAC verify across keyring.

HARD MODE: blank and rebuild in 48h.
"""
from __future__ import annotations

import hashlib
import hmac

from lab_10_01_rotation_window import Keyring


def mac(key: bytes, msg: bytes) -> bytes:
    return hmac.new(key, msg, hashlib.sha256).digest()


def verify_with_keyring(kr: Keyring, msg: bytes, tag: bytes) -> bool:
    for k in kr.verify_keys():
        if hmac.compare_digest(mac(k, msg), tag):
            return True
    return False


def revoke_previous(kr: Keyring) -> None:
    kr.previous = None
