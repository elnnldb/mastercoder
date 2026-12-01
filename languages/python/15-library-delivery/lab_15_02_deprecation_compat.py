"""Lab 15-02 — Deprecation & compat shims

**WHY:** Breaking users without a shim is a delivery failure.
Warn once, keep behavior, schedule removal.

**WORKED EXAMPLE:** old_name() warns and delegates to new_name().

**HARD MODE:** Add version-gated removal schedule metadata.
"""
from __future__ import annotations
import warnings
from typing import Callable, TypeVar

T = TypeVar("T")


def new_name(x: int) -> int:
    return x + 1


def deprecated(message: str) -> Callable[[Callable[..., T]], Callable[..., T]]:
    def deco(fn: Callable[..., T]) -> Callable[..., T]:
        def wrapper(*args, **kwargs) -> T:
            warnings.warn(message, DeprecationWarning, stacklevel=2)
            return fn(*args, **kwargs)
        wrapper.__name__ = fn.__name__
        return wrapper
    return deco


@deprecated("old_name is deprecated; use new_name")
def old_name(x: int) -> int:
    return new_name(x)
