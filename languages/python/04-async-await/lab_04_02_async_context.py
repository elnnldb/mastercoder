"""Lab 04-02 — async context managers & iterators

**WHY:** Resource leaks in async code come from missing __aexit__ /
broken async-for cleanup.

**WORKED EXAMPLE:** AsyncConnection open/close; async iterate lines.

**HARD MODE:** Nest contexts; prove aclose on early break.
"""
from __future__ import annotations
from typing import AsyncIterator


class AsyncConnection:
    def __init__(self, name: str) -> None:
        self.name = name
        self.open = False

    async def __aenter__(self) -> AsyncConnection:
        self.open = True
        return self

    async def __aexit__(self, exc_type, exc, tb) -> None:
        self.open = False

    async def ping(self) -> str:
        if not self.open:
            raise RuntimeError("connection closed")
        return f"pong:{self.name}"


class AsyncLines:
    def __init__(self, text: str) -> None:
        self._lines = text.splitlines()

    def __aiter__(self) -> AsyncIterator[str]:
        return self._gen()

    async def _gen(self) -> AsyncIterator[str]:
        for line in self._lines:
            yield line.strip()


async def collect_lines(text: str) -> list[str]:
    out: list[str] = []
    async for line in AsyncLines(text):
        if line:
            out.append(line)
    return out
