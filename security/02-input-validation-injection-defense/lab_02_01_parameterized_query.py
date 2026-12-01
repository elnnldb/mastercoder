"""Lab 02-01 — Parameterized query defense

**WHY:** Never interpolate user input into SQL text; bind parameters.
**WORKED EXAMPLE:** SELECT ... WHERE id=? with ("42",).
**HARD MODE:** Rebuild safe builder; reject unsafe concat paths.
DEFENSIVE ONLY — no attack payloads as the learning goal.
"""
from __future__ import annotations
from dataclasses import dataclass

ALLOWED_TABLES = frozenset({"users", "orders", "products"})
ALLOWED_COLUMNS = frozenset({"id", "email", "status", "name"})

@dataclass(frozen=True)
class BoundQuery:
    sql: str
    params: tuple[object, ...]

class QueryDefenseError(ValueError):
    pass

def select_by_column(table: str, column: str, value: object) -> BoundQuery:
    if table not in ALLOWED_TABLES:
        raise QueryDefenseError(f"table not allowed: {table}")
    if column not in ALLOWED_COLUMNS:
        raise QueryDefenseError(f"column not allowed: {column}")
    sql = f"SELECT * FROM {table} WHERE {column} = ?"
    return BoundQuery(sql, (value,))

def reject_raw_interpolation(sql_template: str) -> None:
    """Fail closed if template looks like it embeds values with quotes."""
    if "'" in sql_template or '"' in sql_template:
        raise QueryDefenseError("raw quoted literals forbidden in templates")
