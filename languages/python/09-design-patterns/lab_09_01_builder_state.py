"""Lab 09-01 — Builder pattern

**WHY:** Multi-field construction with required stages beats telescoping
ctors and half-built objects.

**WORKED EXAMPLE:** QueryBuilder must set table before build().

**HARD MODE:** Encode stages with separate types (type-state).
"""
from __future__ import annotations
from dataclasses import dataclass, field


@dataclass
class Query:
    table: str
    columns: list[str] = field(default_factory=lambda: ["*"])
    where: str | None = None
    limit: int | None = None

    def sql(self) -> str:
        cols = ", ".join(self.columns)
        q = f"SELECT {cols} FROM {self.table}"
        if self.where:
            q += f" WHERE {self.where}"
        if self.limit is not None:
            q += f" LIMIT {self.limit}"
        return q


class QueryBuilder:
    def __init__(self) -> None:
        self._table: str | None = None
        self._columns: list[str] = ["*"]
        self._where: str | None = None
        self._limit: int | None = None

    def table(self, name: str) -> QueryBuilder:
        self._table = name
        return self

    def select(self, *cols: str) -> QueryBuilder:
        self._columns = list(cols) if cols else ["*"]
        return self

    def where(self, clause: str) -> QueryBuilder:
        self._where = clause
        return self

    def limit(self, n: int) -> QueryBuilder:
        if n < 0:
            raise ValueError("limit must be >= 0")
        self._limit = n
        return self

    def build(self) -> Query:
        if not self._table:
            raise ValueError("table is required")
        return Query(self._table, self._columns, self._where, self._limit)
