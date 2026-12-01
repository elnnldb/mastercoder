"""Lab 03-02 — DIP notifier

WHY: Depend on abstractions. Swap email/SMS without rewriting order flow.

WORKED EXAMPLE: Notifier protocol; EmailNotifier + RecordingNotifier.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations

from typing import Protocol


class Notifier(Protocol):
    def notify(self, to: str, message: str) -> None: ...


class EmailNotifier:
    def __init__(self) -> None:
        self.sent: list[tuple[str, str]] = []

    def notify(self, to: str, message: str) -> None:
        self.sent.append((to, message))


class SmsNotifier:
    def __init__(self) -> None:
        self.sent: list[tuple[str, str]] = []

    def notify(self, to: str, message: str) -> None:
        self.sent.append((to, f"SMS:{message}"))


class Checkout:
    def __init__(self, notifier: Notifier) -> None:
        self.notifier = notifier

    def complete(self, email: str, order_id: str) -> None:
        self.notifier.notify(email, f"order {order_id} placed")
