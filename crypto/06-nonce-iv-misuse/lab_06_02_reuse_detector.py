"""Lab 06-02 — reuse detector for ciphertext headers

WHY: Logs/metrics can flag (key_id, nonce) collisions before damage spreads.

WORKED EXAMPLE: parse header nonce||ct; detect duplicate nonces.

HARD MODE: blank and rebuild in 48h.
"""
from __future__ import annotations


class ReuseDetector:
    def __init__(self, nonce_len: int = 16):
        self.nonce_len = nonce_len
        self._seen: set[bytes] = set()

    def check_blob(self, blob: bytes) -> bytes:
        if len(blob) < self.nonce_len:
            raise ValueError("short blob")
        nonce = blob[: self.nonce_len]
        if nonce in self._seen:
            raise ValueError("nonce reuse")
        self._seen.add(nonce)
        return nonce
