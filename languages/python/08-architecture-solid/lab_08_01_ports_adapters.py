"""Lab 08-01 — Ports & adapters (DIP)

**WHY:** Domain depending on concrete IO freezes tests and swaps.
Ports (protocols) + adapters invert the dependency.

**WORKED EXAMPLE:** TransferService uses LedgerPort; InMemoryLedger works in tests.

**HARD MODE:** Add failing adapter; prove domain stays pure.
"""
from __future__ import annotations
from dataclasses import dataclass, field
from typing import Protocol


class LedgerPort(Protocol):
    def get_balance(self, account: str) -> int: ...
    def apply(self, account: str, delta: int) -> int: ...


@dataclass
class InMemoryLedger:
    balances: dict[str, int] = field(default_factory=dict)

    def get_balance(self, account: str) -> int:
        return self.balances.get(account, 0)

    def apply(self, account: str, delta: int) -> int:
        bal = self.get_balance(account) + delta
        if bal < 0:
            raise ValueError("insufficient funds")
        self.balances[account] = bal
        return bal


@dataclass
class TransferService:
    ledger: LedgerPort

    def transfer(self, src: str, dst: str, amount: int) -> None:
        if amount <= 0:
            raise ValueError("amount must be positive")
        self.ledger.apply(src, -amount)
        self.ledger.apply(dst, amount)
