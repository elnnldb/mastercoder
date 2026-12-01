"""Lab 07-01 — ExceptionGroup & cause chains

**WHY:** Concurrent failures need ExceptionGroup; boundaries need
explicit cause (__cause__) not lost context.

**WORKED EXAMPLE:** gather_errors wraps; wrap_cause chains KeyError→DomainError.

**HARD MODE:** Use except* filters; teach when to collapse groups.
"""
from __future__ import annotations


class DomainError(Exception):
    pass


def wrap_cause(key: str, mapping: dict[str, str]) -> str:
    try:
        return mapping[key]
    except KeyError as exc:
        raise DomainError(f"missing key: {key}") from exc


def gather_errors(actions: list) -> None:
    """Run callables; if any fail, raise ExceptionGroup."""
    errors: list[BaseException] = []
    for action in actions:
        try:
            action()
        except BaseException as exc:
            errors.append(exc)
    if errors:
        raise ExceptionGroup("actions failed", errors)
