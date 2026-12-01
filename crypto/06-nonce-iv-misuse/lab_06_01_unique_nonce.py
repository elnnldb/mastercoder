"""Lab 06-01 — unique nonce policy

WHY: Under many modes, nonce reuse with the same key is catastrophic.
Generate random 96–128-bit nonces or use a counter carefully.

WORKED EXAMPLE: NonceVault refuses duplicates for a key id.

HARD MODE: blank and rebuild in 48h.
"""
from __future__ import annotations

import os


class NonceVault:
    def __init__(self):
        self._seen: set[tuple[str, bytes]] = set()

    def fresh(self, key_id: str, nbytes: int = 12) -> bytes:
        for _ in range(8):
            n = os.urandom(nbytes)
            k = (key_id, n)
            if k not in self._seen:
                self._seen.add(k)
                return n
        raise RuntimeError("failed to allocate unique nonce")

    def remember(self, key_id: str, nonce: bytes) -> None:
        k = (key_id, nonce)
        if k in self._seen:
            raise ValueError("nonce reuse detected")
        self._seen.add(k)
