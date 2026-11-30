"""Lab 05-01 — Thread-safe counter

**WHY:** Lost updates under threads are silent and intermittent.
Lock discipline beats wishful thinking about the GIL.

**WORKED EXAMPLE:** 8 threads × 1000 increments → exactly 8000.

**HARD MODE:** Implement with atomic via ctypes or multiprocessing.Value.
"""
from __future__ import annotations
from threading import Lock, Thread


class Counter:
    def __init__(self) -> None:
        self._value = 0
        self._lock = Lock()

    def incr(self, n: int = 1) -> None:
        with self._lock:
            self._value += n

    @property
    def value(self) -> int:
        with self._lock:
            return self._value


def hammer(threads: int = 8, per_thread: int = 1000) -> int:
    c = Counter()

    def work() -> None:
        for _ in range(per_thread):
            c.incr()

    ts = [Thread(target=work) for _ in range(threads)]
    for t in ts:
        t.start()
    for t in ts:
        t.join()
    return c.value
