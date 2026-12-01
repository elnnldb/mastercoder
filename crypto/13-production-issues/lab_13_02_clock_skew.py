"""Lab 13-02 — clock skew + RNG failure

WHY: Token expiry assumes synced clocks. CSPRNG failure must fail closed —
never fall back to insecure randomness.

WORKED EXAMPLE: validity window with skew; require_csprng raises if secrets broken.

HARD MODE: blank and rebuild in 48h.
"""
from __future__ import annotations

import secrets


def in_validity(now: int, not_before: int, not_after: int, skew: int = 60) -> bool:
    if not_before > not_after:
        return False
    return (not_before - skew) <= now <= (not_after + skew)


def require_csprng(probe=None) -> bytes:
    """Return 32 CSPRNG bytes or raise. Never silently weaken.

    `probe` is an optional callable for tests that simulates RNG failure.
    """
    fn = probe or (lambda n: secrets.token_bytes(n))
    try:
        out = fn(32)
    except Exception as e:  # noqa: BLE001 — fail closed on any RNG error
        raise RuntimeError("CSPRNG unavailable") from e
    if not isinstance(out, (bytes, bytearray)) or len(out) < 32:
        raise RuntimeError("CSPRNG returned insufficient entropy")
    return bytes(out)
