"""Lab 09-02 — Per-IP throttle

**WHY:** Isolate noisy clients without global outage.
**WORKED EXAMPLE:** same IP denied after N; other IP still ok.
**HARD MODE:** Rebuild map of buckets.
"""
from __future__ import annotations
from lab_09_01_token_bucket import TokenBucket

class IpThrottle:
    def __init__(self, capacity: float, refill_per_sec: float):
        self.capacity = capacity
        self.refill_per_sec = refill_per_sec
        self._buckets: dict[str, TokenBucket] = {}

    def allow(self, ip: str, now: float) -> bool:
        if ip not in self._buckets:
            self._buckets[ip] = TokenBucket.new(self.capacity, self.refill_per_sec, now)
        return self._buckets[ip].allow(now)
