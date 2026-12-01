"""Lab 06-01 — Event bus

WHY: Decouple producers from consumers via typed topics.

WORKED EXAMPLE: publish OrderPlaced; two handlers fire in order.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations

from collections import defaultdict
from typing import Callable, Any


Handler = Callable[[dict[str, Any]], None]


class EventBus:
    def __init__(self) -> None:
        self._subs: dict[str, list[Handler]] = defaultdict(list)

    def subscribe(self, topic: str, handler: Handler) -> None:
        self._subs[topic].append(handler)

    def publish(self, topic: str, payload: dict[str, Any]) -> int:
        n = 0
        for h in self._subs.get(topic, []):
            h(payload)
            n += 1
        return n
