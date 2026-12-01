"""Lab 08-01 — Embedding store

**WHY:** Vector DBs are ID → embedding maps with metadata — start there before ANN magic.

**WORKED EXAMPLE:** upsert two vectors; fetch by id; count.

**HARD MODE:** Wipe; add namespace partitioning; teach dimension checks.
"""
from __future__ import annotations

from typing import Sequence


class EmbeddingStore:
    def __init__(self, dim: int) -> None:
        self.dim = dim
        self._vecs: dict[str, list[float]] = {}

    def upsert(self, doc_id: str, vector: Sequence[float]) -> None:
        if len(vector) != self.dim:
            raise ValueError("dim mismatch")
        self._vecs[doc_id] = [float(x) for x in vector]

    def get(self, doc_id: str) -> list[float] | None:
        v = self._vecs.get(doc_id)
        return list(v) if v is not None else None

    def __len__(self) -> int:
        return len(self._vecs)

    def items(self):
        return self._vecs.items()
