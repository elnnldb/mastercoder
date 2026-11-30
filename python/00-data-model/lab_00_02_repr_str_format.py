"""Lab 00-02 — repr / str / format and containers

**WHY:** Ambiguous __repr__/__str__ burns hours in production logs.
format_spec lets types participate cleanly in f-strings.

**WORKED EXAMPLE:** User(id=1,name="Ada") repr is unambiguous;
str is human; format with "short"/"full".

**HARD MODE:** Rebuild; explain when __repr__ must be eval-ish vs diagnostic.
"""
from __future__ import annotations


class User:
    def __init__(self, user_id: int, name: str, email: str = "") -> None:
        self.user_id = user_id
        self.name = name
        self.email = email

    def __repr__(self) -> str:
        return f"User(user_id={self.user_id!r}, name={self.name!r}, email={self.email!r})"

    def __str__(self) -> str:
        return self.name

    def __format__(self, format_spec: str) -> str:
        if format_spec in ("", "full"):
            return f"{self.name} <{self.email}>" if self.email else self.name
        if format_spec == "short":
            return f"{self.name}#{self.user_id}"
        raise ValueError(f"Unknown format_spec: {format_spec!r}")


def summarize_users(users: list[User]) -> str:
    """Diagnostic repr-list for logs (unambiguous)."""
    return "[" + ", ".join(repr(u) for u in users) + "]"
