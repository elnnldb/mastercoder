"""Lab 09-02 — transcript accumulate

WHY: Handshake integrity binds to the transcript hash of messages exchanged.
Sketch: append messages; digest; domain-separate labels.

HARD MODE: blank and rebuild in 48h.
"""
from __future__ import annotations

import hashlib


class Transcript:
    def __init__(self):
        self._parts: list[bytes] = []

    def add(self, label: str, msg: bytes) -> None:
        self._parts.append(label.encode() + b":" + msg)

    def digest(self) -> bytes:
        h = hashlib.sha256()
        for p in self._parts:
            h.update(p)
        return h.digest()
