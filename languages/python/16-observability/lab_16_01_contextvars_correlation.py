"""Lab 16-01 — contextvars correlation

**WHY:** Without request-scoped IDs, logs and metrics cannot join a single
user journey across threads/tasks. contextvars propagate correctly under
asyncio and ThreadPoolExecutor copy-context.

**WORKED EXAMPLE:** bind_correlation(trace_id, span_id); log_fields merges them;
nested bind resets cleanly.

**HARD MODE:** Add baggage dict merge + redact keys matching password|token.
"""
from __future__ import annotations
from contextvars import ContextVar, Token
from typing import Any

_trace_id: ContextVar[str | None] = ContextVar("trace_id", default=None)
_span_id: ContextVar[str | None] = ContextVar("span_id", default=None)
_baggage: ContextVar[dict[str, str] | None] = ContextVar("baggage", default=None)


def bind_correlation(
    *,
    trace_id: str | None = None,
    span_id: str | None = None,
    baggage: dict[str, str] | None = None,
) -> tuple[Token, Token, Token]:
    """Bind correlation fields; return tokens for reset_correlation."""
    t1 = _trace_id.set(trace_id)
    t2 = _span_id.set(span_id)
    t3 = _baggage.set(dict(baggage) if baggage else None)
    return t1, t2, t3


def reset_correlation(tokens: tuple[Token, Token, Token]) -> None:
    t1, t2, t3 = tokens
    _trace_id.reset(t1)
    _span_id.reset(t2)
    _baggage.reset(t3)


def correlation_fields() -> dict[str, Any]:
    """Return current correlation payload (omit unset keys)."""
    out: dict[str, Any] = {}
    tid = _trace_id.get()
    sid = _span_id.get()
    bag = _baggage.get()
    if tid is not None:
        out["trace_id"] = tid
    if sid is not None:
        out["span_id"] = sid
    if bag:
        out["baggage"] = dict(bag)
    return out


def log_fields(event: str, **fields: Any) -> dict[str, Any]:
    """Structlog-style event dict: event + fields + correlation."""
    return {"event": event, **fields, **correlation_fields()}
