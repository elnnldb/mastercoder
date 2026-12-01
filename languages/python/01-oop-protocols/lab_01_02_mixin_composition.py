"""Lab 01-02 — Mixin composition over deep inheritance

**WHY:** Deep hierarchies rot. Mixins / composition keep orthogonal
concerns (repr, validation, timestamping) composable.

**WORKED EXAMPLE:** AuditedAccount mixes TimestampMixin + ValidatedMixin.

**HARD MODE:** Replace inheritance with composition; same tests green.
"""
from __future__ import annotations
from datetime import datetime, timezone


class TimestampMixin:
    def __init__(self, *args, **kwargs) -> None:
        super().__init__(*args, **kwargs)
        self.created_at = datetime.now(timezone.utc)

    def age_seconds(self, now: datetime | None = None) -> float:
        now = now or datetime.now(timezone.utc)
        return (now - self.created_at).total_seconds()


class ValidatedMixin:
    MIN = 0

    def __init__(self, *args, **kwargs) -> None:
        super().__init__(*args, **kwargs)

    def validate_amount(self, amount: float) -> float:
        if amount < self.MIN:
            raise ValueError(f"amount {amount} < {self.MIN}")
        return amount


class Account:
    def __init__(self, owner: str, balance: float = 0.0) -> None:
        self.owner = owner
        self.balance = balance

    def deposit(self, amount: float) -> float:
        self.balance += amount
        return self.balance


class AuditedAccount(TimestampMixin, ValidatedMixin, Account):
    def deposit(self, amount: float) -> float:
        amount = self.validate_amount(amount)
        return super().deposit(amount)
