"""Lab 03-01 — Topic router with wildcards

**WHY:** Topic hierarchies route events; wildcards expand fanout carefully.

**WORKED EXAMPLE:** 'sensors/+/temp' matches 'sensors/a/temp' not 'sensors/a/b/temp'.

**HARD MODE:** Wipe; add multi-level '#'; teach filter explosion.
"""
from __future__ import annotations

from collections import defaultdict
from typing import Callable


def topic_match(pattern: str, topic: str) -> bool:
    pp, tt = pattern.split("/"), topic.split("/")
    i = j = 0
    while i < len(pp) and j < len(tt):
        if pp[i] == "#":
            return True
        if pp[i] != "+" and pp[i] != tt[j]:
            return False
        i += 1
        j += 1
    return i == len(pp) and j == len(tt)


class TopicBus:
    def __init__(self) -> None:
        self._subs: dict[str, list[Callable[[str, object], None]]] = defaultdict(list)

    def subscribe(self, pattern: str, handler: Callable[[str, object], None]) -> None:
        self._subs[pattern].append(handler)

    def publish(self, topic: str, payload: object) -> int:
        n = 0
        for pattern, handlers in self._subs.items():
            if topic_match(pattern, topic):
                for h in handlers:
                    h(topic, payload)
                    n += 1
        return n
