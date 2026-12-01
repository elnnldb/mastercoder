"""Lab 01-02 — streaming hash

WHY: Large files must be hashed incrementally without loading everything.

WORKED EXAMPLE: update in chunks equals one-shot digest.

HARD MODE: blank and rebuild in 48h.
"""
from __future__ import annotations

import hashlib
from typing import Iterable


def sha256_stream(chunks: Iterable[bytes]) -> bytes:
    h = hashlib.sha256()
    for c in chunks:
        h.update(c)
    return h.digest()
