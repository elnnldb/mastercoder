"""Lab 01-01 — ABCs and structural protocols

**WHY:** Nominal ABCs vs structural Protocol — experts choose deliberately
for testability and library boundaries.

**WORKED EXAMPLE:** Serializer ABC forces methods; Readable Protocol
accepts any object with .read() returning str.

**HARD MODE:** Rebuild; explain when @runtime_checkable helps vs lies.
"""
from __future__ import annotations
from abc import ABC, abstractmethod
from typing import Protocol, runtime_checkable


class Serializer(ABC):
    @abstractmethod
    def dumps(self, obj: object) -> str: ...

    @abstractmethod
    def loads(self, data: str) -> object: ...


class JsonLikeSerializer(Serializer):
    def dumps(self, obj: object) -> str:
        if isinstance(obj, str):
            return f'"{obj}"'
        if isinstance(obj, (int, float)):
            return str(obj)
        if obj is None:
            return "null"
        raise TypeError(f"unsupported: {type(obj)!r}")

    def loads(self, data: str) -> object:
        data = data.strip()
        if data == "null":
            return None
        if data.startswith('"') and data.endswith('"'):
            return data[1:-1]
        if "." in data:
            return float(data)
        return int(data)


@runtime_checkable
class Readable(Protocol):
    def read(self) -> str: ...


class StringSource:
    def __init__(self, text: str) -> None:
        self._text = text

    def read(self) -> str:
        return self._text


def slurp(source: Readable) -> str:
    return source.read().strip()
