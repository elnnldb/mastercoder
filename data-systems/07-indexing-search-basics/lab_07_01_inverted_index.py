"""Lab 07-01 — Inverted index

**WHY:** Search is pointers from terms to docs — not scanning every document.

**WORKED EXAMPLE:** index two docs; query 'cat' → doc ids.

**HARD MODE:** Wipe; add AND query intersection; teach posting lists.
"""
from __future__ import annotations

from collections import defaultdict


class InvertedIndex:
    def __init__(self) -> None:
        self._postings: dict[str, set[str]] = defaultdict(set)

    def add(self, doc_id: str, text: str) -> None:
        for term in text.lower().split():
            self._postings[term].add(doc_id)

    def search(self, term: str) -> set[str]:
        return set(self._postings.get(term.lower(), set()))

    def search_and(self, *terms: str) -> set[str]:
        if not terms:
            return set()
        sets = [self.search(t) for t in terms]
        out = sets[0]
        for s in sets[1:]:
            out &= s
        return out
