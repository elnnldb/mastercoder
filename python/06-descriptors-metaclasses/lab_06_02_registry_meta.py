"""Lab 06-02 — Metaclass registry

**WHY:** Plugin registries via metaclasses (or __init_subclass__) enable
open extension without editing a central switch.

**WORKED EXAMPLE:** Handler subclasses auto-register by name.

**HARD MODE:** Replace metaclass with __init_subclass__; same API.
"""
from __future__ import annotations
from typing import ClassVar


class HandlerMeta(type):
    registry: ClassVar[dict[str, type]] = {}

    def __new__(mcls, name, bases, namespace, **kwargs):
        cls = super().__new__(mcls, name, bases, namespace)
        key = namespace.get("name")
        if key:
            mcls.registry[key] = cls
        return cls


class Handler(metaclass=HandlerMeta):
    name: ClassVar[str] = ""

    def handle(self, payload: str) -> str:
        raise NotImplementedError


class PingHandler(Handler):
    name = "ping"

    def handle(self, payload: str) -> str:
        return f"pong:{payload}"


class EchoHandler(Handler):
    name = "echo"

    def handle(self, payload: str) -> str:
        return payload


def dispatch(name: str, payload: str) -> str:
    cls = HandlerMeta.registry.get(name)
    if cls is None:
        raise KeyError(name)
    return cls().handle(payload)
