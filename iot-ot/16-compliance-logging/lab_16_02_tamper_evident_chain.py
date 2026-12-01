"""Lab 16-02 — Tamper-evident hash chain

**WHY:** Hash-chained audit entries make silent edits detectable — compliance hygiene.

**WORKED EXAMPLE:** tamper middle entry → verify fails.

**HARD MODE:** Wipe; add signatures; teach WORM storage.
"""
from __future__ import annotations

import hashlib


class HashChain:
    def __init__(self) -> None:
        self.entries: list[tuple[str, str]] = []  # (payload, hash)

    def append(self, payload: str) -> str:
        prev = self.entries[-1][1] if self.entries else "GENESIS"
        h = hashlib.sha256(f"{prev}:{payload}".encode()).hexdigest()
        self.entries.append((payload, h))
        return h

    def verify(self) -> bool:
        prev = "GENESIS"
        for payload, h in self.entries:
            expect = hashlib.sha256(f"{prev}:{payload}".encode()).hexdigest()
            if h != expect:
                return False
            prev = h
        return True
