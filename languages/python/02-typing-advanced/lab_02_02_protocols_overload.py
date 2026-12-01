"""Lab 02-02 — Protocol + overload mastery

**WHY:** Overloads document return-type variance; Protocols keep
duck-typed APIs statically checkable.

**WORKED EXAMPLE:** parse("42") -> int; parse("x", as_type=str) -> str;
SizedCloseable Protocol.

**HARD MODE:** Add overload for list[str] → list[int]; teach overload order.
"""
from __future__ import annotations
from typing import Protocol, overload, Literal


class SizedCloseable(Protocol):
    def close(self) -> None: ...
    def __len__(self) -> int: ...


class Buffer:
    def __init__(self, data: bytes) -> None:
        self._data = data
        self.closed = False

    def close(self) -> None:
        self.closed = True

    def __len__(self) -> int:
        return len(self._data)


def ensure_closed(resource: SizedCloseable) -> int:
    n = len(resource)
    resource.close()
    return n


@overload
def parse(text: str) -> int: ...


@overload
def parse(text: str, as_type: Literal["int"]) -> int: ...


@overload
def parse(text: str, as_type: Literal["str"]) -> str: ...


def parse(text: str, as_type: Literal["int", "str"] = "int") -> int | str:
    if as_type == "str":
        return text
    return int(text)
