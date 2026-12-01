"""Lab 10-01 — rotation window

WHY: During rotation, verify with current+previous; seal only with current.

WORKED EXAMPLE: dual-key verify window.

HARD MODE: blank and rebuild in 48h.
"""
from __future__ import annotations

from dataclasses import dataclass, field


@dataclass
class Keyring:
    current: bytes
    previous: bytes | None = None

    def seal_key(self) -> bytes:
        return self.current

    def verify_keys(self) -> list[bytes]:
        keys = [self.current]
        if self.previous is not None:
            keys.append(self.previous)
        return keys

    def rotate(self, new_key: bytes) -> None:
        self.previous = self.current
        self.current = new_key
