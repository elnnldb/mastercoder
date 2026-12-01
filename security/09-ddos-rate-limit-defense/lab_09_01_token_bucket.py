"""Lab 09-01 — Token-bucket rate limit

**WHY:** Rate limits blunt abuse and flooding (defense).
**WORKED EXAMPLE:** capacity 3, refill 1/s — fourth immediate call denied.
**HARD MODE:** Rebuild bucket without looking.
"""
from __future__ import annotations
from dataclasses import dataclass

@dataclass
class TokenBucket:
    capacity: float
    refill_per_sec: float
    tokens: float
    last_ts: float

    @classmethod
    def new(cls, capacity: float, refill_per_sec: float, now: float) -> "TokenBucket":
        return cls(capacity, refill_per_sec, capacity, now)

    def allow(self, now: float, cost: float = 1.0) -> bool:
        elapsed = max(0.0, now - self.last_ts)
        self.tokens = min(self.capacity, self.tokens + elapsed * self.refill_per_sec)
        self.last_ts = now
        if self.tokens >= cost:
            self.tokens -= cost
            return True
        return False
