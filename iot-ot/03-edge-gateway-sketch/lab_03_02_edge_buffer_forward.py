"""Lab 03-02 — Edge buffer & forward

**WHY:** Edges buffer when cloud is down — bound the buffer or lose history forever.

**WORKED EXAMPLE:** offline stores; online flushes in order.

**HARD MODE:** Wipe; add drop-oldest; teach store-and-forward.
"""
from __future__ import annotations

class EdgeBuffer:
    def __init__(self, capacity: int = 100) -> None:
        self.capacity = capacity
        self._buf: list[dict] = []
        self.online = True
        self.forwarded: list[dict] = []

    def ingest(self, event: dict) -> None:
        if self.online:
            self.forwarded.append(event)
            return
        if len(self._buf) >= self.capacity:
            self._buf.pop(0)
        self._buf.append(event)

    def go_online(self) -> None:
        self.online = True
        while self._buf:
            self.forwarded.append(self._buf.pop(0))
