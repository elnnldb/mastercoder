"""Lab 19-02 — signal + asyncio graceful stop

**WHY:** Production services stop on SIGTERM. The loop must install a
handler that flips a stop event; the main supervisor drains work then exits.

**WORKED EXAMPLE:** GracefulRunner.run until stop; request_stop() or
simulate_signal stops the loop cleanly; on_shutdown hooks run once.

**HARD MODE:** Dual-signal: first SIGTERM drains, second forces exit.
"""
from __future__ import annotations
import asyncio
from typing import Awaitable, Callable


class GracefulRunner:
    def __init__(self) -> None:
        self._stop = asyncio.Event()
        self._shutdown_hooks: list[Callable[[], Awaitable[None]]] = []
        self.started = False
        self.stopped = False
        self.shutdown_ran = 0

    def on_shutdown(self, hook: Callable[[], Awaitable[None]]) -> None:
        self._shutdown_hooks.append(hook)

    def request_stop(self) -> None:
        self._stop.set()

    def simulate_signal(self, _signum: int = 15) -> None:
        """Test stand-in for loop.add_signal_handler(SIGTERM, ...)."""
        self.request_stop()

    async def run(self, tick: Callable[[], Awaitable[None]], *, max_ticks: int = 1000) -> int:
        """Run tick() until stop requested or max_ticks. Then drain hooks."""
        self.started = True
        ticks = 0
        try:
            while not self._stop.is_set() and ticks < max_ticks:
                await tick()
                ticks += 1
                await asyncio.sleep(0)  # yield
        finally:
            for hook in self._shutdown_hooks:
                await hook()
                self.shutdown_ran += 1
            self.stopped = True
        return ticks
