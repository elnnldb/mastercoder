"""Lab 02-01 — Module dependency graph

WHY: Boundaries are edges. Model imports as a digraph before cycles appear.

WORKED EXAMPLE: api→domain←infra; api must not import infra.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations

from collections import defaultdict


class ModuleGraph:
    def __init__(self) -> None:
        self._edges: dict[str, set[str]] = defaultdict(set)

    def add(self, src: str, dst: str) -> None:
        if src == dst:
            raise ValueError("self edge")
        self._edges[src].add(dst)
        self._edges.setdefault(dst, set())

    def depends_on(self, src: str) -> set[str]:
        return set(self._edges.get(src, set()))

    def modules(self) -> set[str]:
        return set(self._edges.keys())

    def layer_ok(self, src: str, dst: str, allowed: dict[str, set[str]]) -> bool:
        return dst in allowed.get(src, set())
