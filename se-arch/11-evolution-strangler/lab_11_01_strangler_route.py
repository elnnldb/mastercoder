"""Lab 11-01 — Strangler route

WHY: Big-bang rewrites fail. Route % traffic to new impl gradually.

WORKED EXAMPLE: path /v2/* → new; else old; percent rollout by key hash.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations

import hashlib


def route(path: str, *, new_prefixes: tuple[str, ...] = ("/v2/",)) -> str:
    for p in new_prefixes:
        if path.startswith(p):
            return "new"
    return "old"


def percent_rollout(key: str, percent: int) -> str:
    if not 0 <= percent <= 100:
        raise ValueError("percent")
    h = int(hashlib.sha256(key.encode()).hexdigest(), 16) % 100
    return "new" if h < percent else "old"
