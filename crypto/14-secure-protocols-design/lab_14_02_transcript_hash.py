"""Lab 14-02 — transcript hash binding

WHY: Bind signatures/MACs to the full conversation so messages cannot be
spliced across sessions.

WORKED EXAMPLE: finalize transcript into a binding tag.

HARD MODE: blank and rebuild in 48h.
"""
from __future__ import annotations

import hashlib
import hmac


def transcript_hash(messages: list[bytes]) -> bytes:
    h = hashlib.sha256()
    for m in messages:
        h.update(len(m).to_bytes(4, "big"))
        h.update(m)
    return h.digest()


def bind_mac(key: bytes, messages: list[bytes]) -> bytes:
    return hmac.new(key, transcript_hash(messages), hashlib.sha256).digest()
