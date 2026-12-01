"""Lab 13-02 — Blameless action items

WHY: Blame freezes learning. Actions are systemic, owned, and due-dated.

WORKED EXAMPLE: reject "be more careful"; accept "add gate X owned by Y".

HARD MODE: blank and rebuild.
"""
from __future__ import annotations

from dataclasses import dataclass
import re


BLAMEY = re.compile(r"\b(careful|mistake|human error|someone forgot)\b", re.I)


@dataclass(frozen=True)
class ActionItem:
    description: str
    owner: str
    due: str

    def is_blameless(self) -> bool:
        return not BLAMEY.search(self.description) and bool(self.owner) and bool(self.due)


def filter_blameless(items: list[ActionItem]) -> list[ActionItem]:
    return [i for i in items if i.is_blameless()]
