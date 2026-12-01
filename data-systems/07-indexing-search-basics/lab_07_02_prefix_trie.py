"""Lab 07-02 — Prefix trie autocomplete

**WHY:** Tries turn prefix queries into walks — autocomplete without full scans.

**WORKED EXAMPLE:** insert cat/car/dog; prefix 'ca' → cat, car.

**HARD MODE:** Wipe; add delete; teach compressed radix trees.
"""
from __future__ import annotations

class TrieNode:
    def __init__(self) -> None:
        self.children: dict[str, TrieNode] = {}
        self.end = False


class Trie:
    def __init__(self) -> None:
        self.root = TrieNode()

    def insert(self, word: str) -> None:
        node = self.root
        for ch in word:
            node = node.children.setdefault(ch, TrieNode())
        node.end = True

    def autocomplete(self, prefix: str) -> list[str]:
        node = self.root
        for ch in prefix:
            if ch not in node.children:
                return []
            node = node.children[ch]
        out: list[str] = []

        def dfs(n: TrieNode, path: str) -> None:
            if n.end:
                out.append(path)
            for ch, child in sorted(n.children.items()):
                dfs(child, path + ch)

        dfs(node, prefix)
        return out
