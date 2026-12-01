"""Lab 07-02 — Structured logging context

**WHY:** Printf logs don't query. Structured fields + contextvars
make request-scoped correlation possible.

**WORKED EXAMPLE:** bind request_id; log_event includes it.

**HARD MODE:** Add redaction filter for password keys.
"""
from __future__ import annotations
from contextvars import ContextVar
from typing import Any

_request_id: ContextVar[str | None] = ContextVar("request_id", default=None)


def bind_request_id(request_id: str):
    return _request_id.set(request_id)


def reset_request_id(token) -> None:
    _request_id.reset(token)


def log_event(event: str, **fields: Any) -> dict[str, Any]:
    payload = {"event": event, **fields}
    rid = _request_id.get()
    if rid is not None:
        payload["request_id"] = rid
    return payload
