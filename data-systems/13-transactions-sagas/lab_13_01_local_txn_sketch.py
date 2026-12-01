"""Lab 13-01 — Local transaction sketch

**WHY:** Local ACID is the foundation — sagas exist because distributed ACID is hard.

**WORKED EXAMPLE:** commit persists; rollback discards staged writes.

**HARD MODE:** Wipe; add isolation levels note; teach dirty reads.
"""
from __future__ import annotations

class LocalTxn:
    def __init__(self) -> None:
        self.data: dict[str, int] = {}
        self._staging: dict[str, int] | None = None

    def begin(self) -> None:
        self._staging = dict(self.data)

    def set(self, key: str, value: int) -> None:
        if self._staging is None:
            raise RuntimeError("no txn")
        self._staging[key] = value

    def commit(self) -> None:
        if self._staging is None:
            raise RuntimeError("no txn")
        self.data = self._staging
        self._staging = None

    def rollback(self) -> None:
        self._staging = None
