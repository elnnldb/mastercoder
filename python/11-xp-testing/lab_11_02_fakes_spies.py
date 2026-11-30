"""Lab 11-02 — Fakes, spies, YAGNI

**WHY:** Mocks over-specify. Fakes implement the port; spies record calls.

**WORKED EXAMPLE:** NotifierPort fake + spy counts; UserService.

**HARD MODE:** Delete a mock assertion that tests implementation not behavior.
"""
from __future__ import annotations
from dataclasses import dataclass, field
from typing import Protocol


class NotifierPort(Protocol):
    def send(self, user_id: str, message: str) -> None: ...


@dataclass
class SpyNotifier:
    calls: list[tuple[str, str]] = field(default_factory=list)

    def send(self, user_id: str, message: str) -> None:
        self.calls.append((user_id, message))


@dataclass
class UserService:
    notifier: NotifierPort

    def welcome(self, user_id: str, name: str) -> None:
        self.notifier.send(user_id, f"Welcome {name}")
