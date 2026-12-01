"""Lab 04-01 — token generate

WHY: Session IDs and API keys need CSPRNG. Use secrets — never random.random.

WORKED EXAMPLE: 32-byte token; uniqueness smoke check.

HARD MODE: blank and rebuild in 48h.
"""
from __future__ import annotations

import secrets


def token_bytes(nbytes: int = 32) -> bytes:
    if nbytes < 16:
        raise ValueError("refusing short tokens")
    return secrets.token_bytes(nbytes)
