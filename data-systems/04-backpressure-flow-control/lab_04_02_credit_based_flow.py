"""Lab 04-02 — Credit-based flow control

**WHY:** Credits stop producers before buffers fill — proactive backpressure.

**WORKED EXAMPLE:** 2 credits; third send blocked until credit returned.

**HARD MODE:** Wipe; model windowed credits; teach TCP-like windows.
"""
from __future__ import annotations

class CreditWindow:
    def __init__(self, credits: int) -> None:
        self._credits = credits
        self.sent = 0

    def try_send(self) -> bool:
        if self._credits <= 0:
            return False
        self._credits -= 1
        self.sent += 1
        return True

    def return_credit(self, n: int = 1) -> None:
        self._credits += n

    @property
    def credits(self) -> int:
        return self._credits
