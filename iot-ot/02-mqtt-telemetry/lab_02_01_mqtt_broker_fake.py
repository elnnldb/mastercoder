"""Lab 02-01 — In-process MQTT broker fake

**WHY:** MQTT is pub/sub with topics — a fake broker teaches retain and subscribe without mosquitto.

**WORKED EXAMPLE:** subscribe then publish → handler gets payload; retain stores last.

**HARD MODE:** Wipe; add wildcards; teach session state.
"""
from __future__ import annotations

from collections import defaultdict
from typing import Callable


class FakeMqttBroker:
    def __init__(self) -> None:
        self._subs: dict[str, list[Callable[[str, bytes], None]]] = defaultdict(list)
        self.retained: dict[str, bytes] = {}

    def subscribe(self, topic: str, handler: Callable[[str, bytes], None]) -> None:
        self._subs[topic].append(handler)
        if topic in self.retained:
            handler(topic, self.retained[topic])

    def publish(self, topic: str, payload: bytes, *, retain: bool = False) -> int:
        if retain:
            self.retained[topic] = payload
        n = 0
        for h in self._subs.get(topic, []):
            h(topic, payload)
            n += 1
        return n
