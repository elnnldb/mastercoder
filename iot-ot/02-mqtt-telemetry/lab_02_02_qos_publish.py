"""Lab 02-02 — QoS 0/1 sketch

**WHY:** QoS0 fire-forget; QoS1 at-least-once with PUBACK — duplicates possible.

**WORKED EXAMPLE:** QoS1 retries until ack; QoS0 never retries.

**HARD MODE:** Wipe; sketch QoS2 handshake; teach when QoS2 is overkill.
"""
from __future__ import annotations

from typing import Callable


class QosClient:
    def __init__(self) -> None:
        self.inbox: list[bytes] = []
        self.pubacks = 0

    def publish(self, payload: bytes, *, qos: int, deliver: Callable[[bytes], None], fail_first: bool = False) -> None:
        if qos == 0:
            try:
                deliver(payload)
                self.inbox.append(payload)
            except Exception:
                return
            return
        if qos == 1:
            attempts = 0
            while True:
                attempts += 1
                try:
                    if fail_first and attempts == 1:
                        raise RuntimeError("drop")
                    deliver(payload)
                    self.inbox.append(payload)
                    self.pubacks += 1
                    return
                except Exception:
                    continue
        raise ValueError("unsupported qos")
