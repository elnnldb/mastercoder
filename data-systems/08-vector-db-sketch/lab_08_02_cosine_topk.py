"""Lab 08-02 — Brute-force cosine top-k

**WHY:** Correctness baseline: score all vectors. ANN is an approximation of this.

**WORKED EXAMPLE:** query near [1,0] returns that id first.

**HARD MODE:** Wipe; add batch queries; teach when brute force wins.
"""
from __future__ import annotations

import math
from typing import Sequence

from lab_08_01_embedding_store import EmbeddingStore


def cosine(a: Sequence[float], b: Sequence[float]) -> float:
    dot = sum(x * y for x, y in zip(a, b))
    na = math.sqrt(sum(x * x for x in a))
    nb = math.sqrt(sum(y * y for y in b))
    if na == 0 or nb == 0:
        return 0.0
    return dot / (na * nb)


def top_k(store: EmbeddingStore, query: Sequence[float], k: int) -> list[tuple[str, float]]:
    scored = [(doc_id, cosine(query, vec)) for doc_id, vec in store.items()]
    scored.sort(key=lambda t: t[1], reverse=True)
    return scored[:k]
