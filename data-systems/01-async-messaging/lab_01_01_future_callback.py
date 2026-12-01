"""Lab 01-01 — Future + callback completion

**WHY:** Callbacks and futures are the language of async messaging boundaries.

**WORKED EXAMPLE:** set_result('ok') notifies waiters and callbacks once.

**HARD MODE:** Wipe; ensure double-complete is rejected; teach race on late callback.
"""
from __future__ import annotations

from typing import Any, Callable


class Future:
    def __init__(self) -> None:
        self._done = False
        self._result: Any = None
        self._error: BaseException | None = None
        self._callbacks: list[Callable[["Future"], None]] = []

    def add_done_callback(self, cb: Callable[["Future"], None]) -> None:
        if self._done:
            cb(self)
        else:
            self._callbacks.append(cb)

    def set_result(self, value: Any) -> None:
        self._complete(value, None)

    def set_exception(self, exc: BaseException) -> None:
        self._complete(None, exc)

    def _complete(self, value: Any, exc: BaseException | None) -> None:
        if self._done:
            raise RuntimeError("future already completed")
        self._done = True
        self._result = value
        self._error = exc
        for cb in list(self._callbacks):
            cb(self)

    def result(self) -> Any:
        if not self._done:
            raise RuntimeError("not done")
        if self._error is not None:
            raise self._error
        return self._result

    @property
    def done(self) -> bool:
        return self._done
